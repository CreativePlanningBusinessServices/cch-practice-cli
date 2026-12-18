use std::path::Path;

use serde_json::{Value, json};

use crate::account;
use crate::auth::authcode::{self, LoginRequest};
use crate::auth::{TokenResponse, now_epoch};
use crate::catalog::catalog;
use crate::client::PracticeClient;
use crate::commands::call::{CallArgs, call};
use crate::config::{AccountEntry, Config};
use crate::error::CliError;
use crate::secrets::{AccountSecrets, CachedToken, SecretStore};

pub struct AddArgs {
    pub alias: String,
    pub client_id: String,
    pub client_secret: String,
    pub integrator_key: String,
    pub redirect_uri: String,
    pub scopes: String,
    /// Port the login listens on when `redirect_uri` is a relay page.
    pub relay_port: u16,
    pub paste: bool,
}

/// Registers `args.alias`, replacing any existing entry: runs the interactive browser login,
/// then writes the config entry and stores the secrets.
///
/// # Errors
///
/// Returns any error from [`authcode::run_login_flow`], [`CliError::Usage`] if the config cannot
/// be loaded or written, and [`CliError::Auth`] if the secret store fails.
pub async fn add(
    config_path: &Path,
    store: &dyn SecretStore,
    http: &reqwest::Client,
    args: &AddArgs,
) -> Result<Value, CliError> {
    let token = authcode::run_login_flow(
        http,
        &LoginRequest {
            authorize_url: &account::authorize_url(),
            token_url: &account::token_url(),
            client_id: &args.client_id,
            client_secret: &args.client_secret,
            redirect_uri: &args.redirect_uri,
            scopes: &args.scopes,
            relay_port: args.relay_port,
            paste: args.paste,
        },
        |authorize_url| {
            let _ = webbrowser::open(authorize_url);
        },
    )
    .await?;
    save_account(config_path, store, args, &token)
}

/// Persists a freshly logged-in account. The config entry is written before the keychain: if the
/// secrets write fails, the config points at an alias with no stored credentials, which is a
/// self-describing, re-runnable state. The reverse order could leave secrets under an alias the
/// config never learns about.
///
/// # Errors
///
/// Returns [`CliError::Usage`] if the config cannot be loaded or written, and [`CliError::Auth`]
/// if the secret store fails.
pub fn save_account(
    config_path: &Path,
    store: &dyn SecretStore,
    args: &AddArgs,
    token: &TokenResponse,
) -> Result<Value, CliError> {
    let mut config = Config::load(config_path)?;
    config.accounts.insert(
        args.alias.clone(),
        AccountEntry {
            client_id: args.client_id.clone(),
            redirect_uri: args.redirect_uri.clone(),
            scopes: args.scopes.clone(),
        },
    );
    let default_alias = config
        .default_account
        .get_or_insert_with(|| args.alias.clone());
    let is_default = *default_alias == args.alias;
    config.save(config_path)?;

    store.delete(&args.alias)?;
    store.set(
        &args.alias,
        &AccountSecrets {
            client_secret: args.client_secret.clone(),
            integrator_key: args.integrator_key.clone(),
            refresh_token: token.refresh_token.clone(),
        },
    )?;
    store.set_token(
        &args.alias,
        &CachedToken {
            access_token: token.access_token.clone(),
            expires_at_epoch: now_epoch() + token.expires_in,
        },
    )?;

    Ok(json!({
        "alias": args.alias,
        "clientId": args.client_id,
        "redirectUri": args.redirect_uri,
        "scopes": args.scopes,
        "default": is_default,
        "added": true,
    }))
}

/// Lists the configured aliases. Secrets are never included.
///
/// # Errors
///
/// Returns [`CliError::Usage`] if the config cannot be loaded.
pub fn list(config_path: &Path) -> Result<Value, CliError> {
    let config = Config::load(config_path)?;
    let accounts: Vec<Value> = config
        .accounts
        .iter()
        .map(|(alias, entry)| {
            json!({
                "alias": alias,
                "clientId": entry.client_id,
                "redirectUri": entry.redirect_uri,
                "scopes": entry.scopes,
                "default": config.default_account.as_deref() == Some(alias.as_str()),
            })
        })
        .collect();
    Ok(json!({"default": config.default_account, "accounts": accounts}))
}

/// Makes `alias` the account used when neither `--account` nor the environment selects one.
///
/// # Errors
///
/// Returns [`CliError::Usage`] if the config cannot be loaded or saved, or `alias` is unknown.
pub fn set_default(config_path: &Path, alias: &str) -> Result<Value, CliError> {
    let mut config = Config::load(config_path)?;
    if !config.accounts.contains_key(alias) {
        return Err(CliError::Usage(format!(
            "unknown account alias '{alias}'; run `cch-practice-cli account list`"
        )));
    }
    config.default_account = Some(alias.to_string());
    config.save(config_path)?;
    Ok(json!({"default": alias}))
}

/// Removes `alias` from the config and deletes its stored secrets and cached token.
///
/// # Errors
///
/// Returns [`CliError::Usage`] if the config cannot be loaded or saved, or `alias` is unknown.
/// Returns [`CliError::Auth`] if the secret store fails.
pub fn remove(config_path: &Path, store: &dyn SecretStore, alias: &str) -> Result<Value, CliError> {
    let mut config = Config::load(config_path)?;
    if !config.accounts.contains_key(alias) {
        return Err(CliError::Usage(format!(
            "unknown account alias '{alias}'; run `cch-practice-cli account list`"
        )));
    }
    // Secrets go first: if the keychain refuses, the alias is still listed and the removal can
    // be retried. The other order would strand the secrets under an alias nothing knows about.
    store.delete(alias)?;
    config.accounts.remove(alias);
    if config.default_account.as_deref() == Some(alias) {
        config.default_account = None;
    }
    config.save(config_path)?;
    Ok(json!({"alias": alias, "removed": true}))
}

/// Verifies stored credentials end to end by fetching the logged-in user's staff profile, which
/// exercises the access token (refreshing it if needed) and the integrator key together.
///
/// # Errors
///
/// Returns any error from the request (see [`PracticeClient::send`]).
pub async fn test(alias: &str, client: &PracticeClient) -> Result<Value, CliError> {
    let api = catalog().require_api("staff")?;
    let operation = api.require_operation("get-logged-in-user-staff-details")?;
    let staff = call(client, api, operation, CallArgs::default()).await?;
    Ok(json!({"alias": alias, "ok": true, "staff": staff}))
}

#[cfg(test)]
mod command_tests;
