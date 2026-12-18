use std::fs::File;
use std::future::Future;
use std::path::PathBuf;
use std::pin::Pin;
use std::sync::{Arc, Mutex};

use rand::Rng;

use crate::auth::loopback;
use crate::auth::{TokenProvider, TokenResponse, now_epoch};
use crate::error::CliError;
use crate::secrets::{AccountSecrets, CachedToken, SecretStore};

/// Port of the default redirect URI, and of the listener a relay page forwards to.
pub const DEFAULT_PORT: u16 = 8899;

/// Every login's `state` starts with this so a callback page shared with another integration can
/// tell the CLI's redirects apart and forward them to the loopback listener instead of handling
/// them itself.
pub const STATE_PREFIX: &str = "cli-";

/// What the interactive login needs from the account being added.
pub struct LoginRequest<'request> {
    pub authorize_url: &'request str,
    pub token_url: &'request str,
    pub client_id: &'request str,
    pub client_secret: &'request str,
    pub redirect_uri: &'request str,
    pub scopes: &'request str,
    /// Port to listen on when `redirect_uri` is a relay page rather than this machine.
    pub relay_port: u16,
    /// Read the redirected URL from stdin instead of listening for it.
    pub paste: bool,
}

/// The redirect URI used when the account names none.
#[must_use]
pub fn default_redirect_uri(port: u16) -> String {
    format!("http://localhost:{port}/callback")
}

/// Checks a `--redirect-uri` value: https anywhere, plain http only on this machine.
///
/// # Errors
///
/// Returns [`CliError::Usage`] if the value is not an http(s) URL, or is plain http to another
/// host, where the authorization code would travel in cleartext.
pub fn validate_redirect_uri(raw: &str) -> Result<String, CliError> {
    let candidate = raw.trim();
    let parsed = url::Url::parse(candidate).map_err(|parse_error| {
        CliError::Usage(format!(
            "invalid --redirect-uri {candidate:?}: {parse_error}"
        ))
    })?;
    match parsed.scheme() {
        "https" => Ok(candidate.to_string()),
        "http" if loopback::loopback_target(candidate).is_some() => Ok(candidate.to_string()),
        "http" => Err(CliError::Usage(format!(
            "--redirect-uri {candidate:?} must use https: the authorization code would travel in cleartext"
        ))),
        other => Err(CliError::Usage(format!(
            "--redirect-uri {candidate:?} must be an http(s) URL, not {other}"
        ))),
    }
}

/// Interactive login: hands the authorize URL to `open_url` (the caller opens a browser), then
/// catches the redirect with a one-shot loopback listener, or reads the pasted redirect URL.
///
/// The listener serves the redirect URI itself when that points at this machine. Otherwise the
/// redirect URI is a relay page, expected to forward the browser to
/// `http://localhost:<relay_port>/callback` with the same query string, and the listener waits
/// there.
///
/// # Errors
///
/// Returns [`CliError::Usage`] if the authorize URL cannot be built. Returns [`CliError::Auth`]
/// if the login is denied, times out, comes back with a mismatched state or no code, the token
/// endpoint rejects the code, or no refresh token is returned. Returns [`CliError::Network`] if
/// the loopback port cannot be bound or the token request cannot be sent or read.
pub async fn run_login_flow(
    http: &reqwest::Client,
    request: &LoginRequest<'_>,
    open_url: impl Fn(&str),
) -> Result<TokenResponse, CliError> {
    let state = login_state();
    let url = build_authorize_url(
        request.authorize_url,
        request.client_id,
        request.redirect_uri,
        request.scopes,
        &state,
    )?;

    // Bind before opening the browser: a busy port must fail up front, and a fast single-sign-on
    // redirect must find the socket already listening.
    let listener = if request.paste {
        None
    } else {
        let target = loopback::loopback_target(request.redirect_uri)
            .unwrap_or_else(|| loopback::relay_target(request.relay_port));
        Some((
            loopback::bind_redirect_listener(&target).await?,
            target.port,
        ))
    };

    eprintln!("Open this URL to log in (or it will open automatically):\n{url}");
    open_url(&url);

    let code = match listener {
        Some((redirect_listener, port)) => {
            eprintln!("Waiting for the OAuth redirect on local port {port} …");
            loopback::wait_for_redirect(redirect_listener, |query| {
                parse_callback_query(query, &state)
            })
            .await?
        }
        None => loopback::read_pasted_redirect(|query| parse_callback_query(query, &state))?,
    };

    let token = request_token(
        http,
        request.token_url,
        request.client_id,
        request.client_secret,
        &[
            ("grant_type", "authorization_code"),
            ("code", &code),
            ("redirect_uri", request.redirect_uri),
        ],
    )
    .await?;

    if token.refresh_token.is_none() {
        return Err(CliError::Auth(
            "no refresh token returned — the scope list must include offline_access, and the \
             client application must be allowed to request it"
                .into(),
        ));
    }
    Ok(token)
}

/// Builds the browser authorize URL: `base_authorize_url` plus the OAuth query parameters.
///
/// # Errors
///
/// Returns [`CliError::Usage`] if `base_authorize_url` is not a valid URL, which happens when
/// `CCH_PRACTICE_LOGIN_BASE` is set to something malformed.
pub fn build_authorize_url(
    base_authorize_url: &str,
    client_id: &str,
    redirect_uri: &str,
    scopes: &str,
    state: &str,
) -> Result<String, CliError> {
    let mut url = url::Url::parse(base_authorize_url).map_err(|parse_error| {
        CliError::Usage(format!(
            "invalid authorize URL '{base_authorize_url}': {parse_error}"
        ))
    })?;
    url.query_pairs_mut()
        .append_pair("response_type", "code")
        .append_pair("client_id", client_id)
        .append_pair("redirect_uri", redirect_uri)
        .append_pair("scope", scopes)
        .append_pair("state", state);
    Ok(url.to_string())
}

fn parse_callback_query(query: &str, expected_state: &str) -> Result<String, CliError> {
    let pairs: Vec<(String, String)> = url::form_urlencoded::parse(query.as_bytes())
        .map(|(key, value)| (key.into_owned(), value.into_owned()))
        .collect();
    let lookup = |name: &str| {
        pairs
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.clone())
    };
    if let Some(oauth_error) = lookup("error") {
        return Err(CliError::Auth(format!(
            "authorization denied: {oauth_error}"
        )));
    }
    if lookup("state").as_deref() != Some(expected_state) {
        return Err(CliError::Auth("state mismatch — retry the login".into()));
    }
    lookup("code").ok_or_else(|| CliError::Auth("no authorization code in callback".into()))
}

fn login_state() -> String {
    format!("{STATE_PREFIX}{}", random_hex(32))
}

fn random_hex(length: usize) -> String {
    const HEX_CHARSET: &[u8] = b"0123456789abcdef";
    let mut rng = rand::rng();
    (0..length)
        .map(|_| HEX_CHARSET[rng.random_range(0..HEX_CHARSET.len())] as char)
        .collect()
}

/// Posts a grant to the token endpoint. CCH authenticates the client with HTTP Basic
/// (`client_id:client_secret`), not with form fields.
async fn request_token(
    http: &reqwest::Client,
    token_url: &str,
    client_id: &str,
    client_secret: &str,
    form: &[(&str, &str)],
) -> Result<TokenResponse, CliError> {
    let response = http
        .post(token_url)
        .basic_auth(client_id, Some(client_secret))
        .form(form)
        .send()
        .await
        .map_err(|send_error| CliError::Network(format!("token request failed: {send_error}")))?;
    let status = response.status();
    let body = response.text().await.map_err(|read_error| {
        CliError::Network(format!("reading token response failed: {read_error}"))
    })?;
    // Throttling and server errors say nothing about the credentials: reporting them as an auth
    // failure would send the user off to log in again for an outage.
    if status.as_u16() == 429 || status.is_server_error() {
        return Err(CliError::Network(format!(
            "token endpoint is unavailable ({status}): {body}"
        )));
    }
    if !status.is_success() {
        return Err(CliError::Auth(format!(
            "token endpoint returned {status}: {body}"
        )));
    }
    serde_json::from_str(&body)
        .map_err(|parse_error| CliError::Auth(format!("bad token response: {parse_error}")))
}

/// Supplies access tokens for one account, refreshing with the stored refresh token when the
/// cached access token has expired.
pub struct AuthCodeProvider {
    http: reqwest::Client,
    alias: String,
    token_url: String,
    client_id: String,
    store: Arc<dyn SecretStore>,
    refresh_lock_path: Option<PathBuf>,
    /// The access token the gateway last rejected. A cached token equal to it is never reused,
    /// even if deleting it from the store failed; a different one, such as a token another
    /// process has stored since, is.
    rejected_token: Mutex<Option<String>>,
}

impl AuthCodeProvider {
    /// `refresh_lock_path` names a file used to serialize refreshes across processes; `None`
    /// skips the lock (tests, or when no config directory is available).
    #[must_use]
    pub fn new(
        http: reqwest::Client,
        alias: String,
        token_url: String,
        client_id: String,
        store: Arc<dyn SecretStore>,
        refresh_lock_path: Option<PathBuf>,
    ) -> Self {
        AuthCodeProvider {
            http,
            alias,
            token_url,
            client_id,
            store,
            refresh_lock_path,
            rejected_token: Mutex::new(None),
        }
    }

    fn cached_access_token(&self) -> Result<Option<String>, CliError> {
        let rejected = self
            .rejected_token
            .lock()
            .ok()
            .and_then(|guard| guard.clone());
        Ok(self
            .store
            .get_token(&self.alias)?
            .filter(|cached| cached.is_valid_at(now_epoch()))
            .map(|cached| cached.access_token)
            .filter(|access_token| rejected.as_deref() != Some(access_token.as_str())))
    }

    /// CCH rotates the refresh token on every use, so two CLI processes refreshing at once would
    /// leave one of them holding a dead token. The refresh therefore runs under an exclusive
    /// file lock, and re-checks the cache once it holds the lock in case another process
    /// refreshed while this one waited.
    async fn refresh_access_token(&self) -> Result<String, CliError> {
        let _lock = self.acquire_refresh_lock();
        if let Some(access_token) = self.cached_access_token()? {
            return Ok(access_token);
        }

        let Some(AccountSecrets {
            client_secret,
            integrator_key,
            refresh_token: Some(current_refresh),
        }) = self.store.get(&self.alias)?
        else {
            return Err(CliError::Auth(format!(
                "no refresh token stored for '{}'; run `cch-practice-cli account add` again",
                self.alias
            )));
        };

        let token = request_token(
            &self.http,
            &self.token_url,
            &self.client_id,
            &client_secret,
            &[
                ("grant_type", "refresh_token"),
                ("refresh_token", &current_refresh),
            ],
        )
        .await
        .map_err(|refresh_error| match refresh_error {
            CliError::Auth(message) => CliError::Auth(format!(
                "refresh failed: {message} — run `cch-practice-cli account add` to re-authenticate"
            )),
            other => other,
        })?;

        // Persist the rotated refresh token BEFORE caching or returning the access token: if
        // the store write fails, handing back a working access token would hide that the next
        // refresh will use a token CCH has already invalidated.
        let rotated_refresh = token.refresh_token.clone().unwrap_or(current_refresh);
        self.store.set(
            &self.alias,
            &AccountSecrets {
                client_secret,
                integrator_key,
                refresh_token: Some(rotated_refresh),
            },
        )?;
        self.store.set_token(
            &self.alias,
            &CachedToken {
                access_token: token.access_token.clone(),
                expires_at_epoch: now_epoch() + token.expires_in,
            },
        )?;
        Ok(token.access_token)
    }

    /// Best effort: a lock that cannot be taken (read-only config dir, unsupported filesystem)
    /// must not stop a single process from refreshing.
    fn acquire_refresh_lock(&self) -> Option<File> {
        let lock_path = self.refresh_lock_path.as_ref()?;
        if let Some(parent) = lock_path.parent() {
            std::fs::create_dir_all(parent).ok()?;
        }
        let lock_file = File::options()
            .create(true)
            .truncate(false)
            .write(true)
            .open(lock_path)
            .ok()?;
        lock_file.lock().ok()?;
        Some(lock_file)
    }
}

impl TokenProvider for AuthCodeProvider {
    fn access_token<'life>(
        &'life self,
    ) -> Pin<Box<dyn Future<Output = Result<String, CliError>> + Send + 'life>> {
        Box::pin(async move {
            if let Some(access_token) = self.cached_access_token()? {
                return Ok(access_token);
            }
            self.refresh_access_token().await
        })
    }

    fn invalidate(&self) {
        if let Ok(Some(cached)) = self.store.get_token(&self.alias)
            && let Ok(mut rejected) = self.rejected_token.lock()
        {
            *rejected = Some(cached.access_token);
        }
        let _ = self.store.delete_token(&self.alias);
    }
}

#[cfg(test)]
mod provider_tests;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn authorize_url_rejects_a_malformed_base() {
        let result = build_authorize_url("not a url", "cid", "https://x/callback", "openid", "s");
        assert!(matches!(result, Err(CliError::Usage(_))));
    }

    #[test]
    fn authorize_url_contains_all_oauth_params() {
        let url_string = build_authorize_url(
            "https://login.cchaxcess.com/ps/auth/v1.0/core/connect/authorize",
            "client-123",
            "https://localhost:8765/callback",
            "openid offline_access",
            "deadbeef",
        )
        .unwrap();
        let parsed = url::Url::parse(&url_string).expect("valid url");
        let params: std::collections::HashMap<String, String> =
            parsed.query_pairs().into_owned().collect();
        assert_eq!(params.len(), 5, "unexpected query params: {params:?}");
        assert_eq!(params["response_type"], "code");
        assert_eq!(params["client_id"], "client-123");
        assert_eq!(params["redirect_uri"], "https://localhost:8765/callback");
        assert_eq!(params["scope"], "openid offline_access");
        assert_eq!(params["state"], "deadbeef");
    }

    #[test]
    fn login_state_carries_the_cli_prefix_so_a_relay_can_recognise_it() {
        let state = login_state();
        assert!(state.starts_with(STATE_PREFIX), "{state}");
        assert_eq!(state.len(), STATE_PREFIX.len() + 32);
        assert_ne!(state, login_state());
    }

    #[test]
    fn redirect_uri_must_be_https_unless_it_is_this_machine() {
        assert_eq!(default_redirect_uri(8899), "http://localhost:8899/callback");
        assert_eq!(
            validate_redirect_uri(" https://relay.example.com/cb?script=1 ").unwrap(),
            "https://relay.example.com/cb?script=1"
        );
        assert!(validate_redirect_uri("http://localhost:8899/callback").is_ok());
        assert!(validate_redirect_uri("http://127.0.0.1/cb").is_ok());
        for rejected in [
            "http://relay.example.com/cb",
            "myapp://callback",
            "not a url",
        ] {
            assert!(
                matches!(validate_redirect_uri(rejected), Err(CliError::Usage(_))),
                "{rejected}"
            );
        }
    }

    #[test]
    fn callback_query_parsing_extracts_code_and_validates_state() {
        let parsed = parse_callback_query("code=abc123&state=EXPECTED", "EXPECTED").unwrap();
        assert_eq!(parsed, "abc123");
        assert!(parse_callback_query("code=abc&state=WRONG", "EXPECTED").is_err());
        assert!(parse_callback_query("error=access_denied&state=EXPECTED", "EXPECTED").is_err());
        assert!(parse_callback_query("state=EXPECTED", "EXPECTED").is_err());
    }
}
