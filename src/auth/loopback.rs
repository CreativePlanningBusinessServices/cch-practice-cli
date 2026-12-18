use std::io::ErrorKind;
use std::sync::Arc;
use std::time::Duration;

use rustls::pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer};
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio_rustls::TlsAcceptor;

use crate::error::CliError;

// A stalled or malicious local connection that never finishes sending its request must not be
// able to hang `account add` forever.
const CONNECTION_READ_TIMEOUT: Duration = Duration::from_secs(30);

// Repeated probe connections (port scanners, browser cert-warning retries) each reset the
// per-connection timeout, so the accept loop also needs a deadline on the whole login attempt.
const LOGIN_FLOW_TIMEOUT: Duration = Duration::from_mins(5);

const LOOPBACK_HOSTS: [&str; 3] = ["localhost", "127.0.0.1", "redirect.localtest.me"];

/// Where the CLI must listen to catch the OAuth redirect itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct LoopbackTarget {
    pub tls: bool,
    pub host: String,
    pub port: u16,
    pub path: String,
}

/// A registered redirect URI the CLI can serve itself: `http` or `https` on a host that resolves
/// to this machine. Any other URI (a relay page on another system) returns `None`.
pub(crate) fn loopback_target(redirect_uri: &str) -> Option<LoopbackTarget> {
    let parsed = url::Url::parse(redirect_uri).ok()?;
    let tls = match parsed.scheme() {
        "https" => true,
        "http" => false,
        _ => return None,
    };
    let host = parsed.host_str()?.to_ascii_lowercase();
    if !LOOPBACK_HOSTS.contains(&host.as_str()) {
        return None;
    }
    Some(LoopbackTarget {
        tls,
        host,
        port: parsed.port_or_known_default()?,
        path: parsed.path().to_string(),
    })
}

/// Where the CLI listens when the registered redirect URI is a page elsewhere that relays the
/// browser back to this machine.
pub(crate) fn relay_target(port: u16) -> LoopbackTarget {
    LoopbackTarget {
        tls: false,
        host: "localhost".into(),
        port,
        path: "/callback".into(),
    }
}

/// A bound socket waiting for the OAuth redirect.
pub(crate) struct RedirectListener {
    listener: TcpListener,
    acceptor: Option<TlsAcceptor>,
    path: String,
}

pub(crate) async fn bind_redirect_listener(
    target: &LoopbackTarget,
) -> Result<RedirectListener, CliError> {
    let acceptor = if target.tls {
        Some(build_loopback_tls_acceptor(&target.host)?)
    } else {
        None
    };
    Ok(RedirectListener {
        listener: bind_callback_listener(target.port).await?,
        acceptor,
        path: target.path.clone(),
    })
}

pub(crate) async fn wait_for_redirect<CallbackValue>(
    redirect_listener: RedirectListener,
    parse_query: impl Fn(&str) -> Result<CallbackValue, CliError>,
) -> Result<CallbackValue, CliError> {
    match tokio::time::timeout(
        LOGIN_FLOW_TIMEOUT,
        accept_callback(
            &redirect_listener.listener,
            redirect_listener.acceptor.as_ref(),
            &redirect_listener.path,
            &parse_query,
        ),
    )
    .await
    {
        Ok(result) => result,
        Err(_) => Err(CliError::Auth(
            "login timed out after 5 minutes; re-run the command (or use --paste)".into(),
        )),
    }
}

pub(crate) fn read_pasted_redirect<CallbackValue>(
    parse_query: impl Fn(&str) -> Result<CallbackValue, CliError>,
) -> Result<CallbackValue, CliError> {
    eprintln!(
        "After logging in, the browser lands on the redirect URI (the page itself may fail to \
         load). Paste the full URL from the address bar:"
    );
    let mut pasted_line = String::new();
    std::io::stdin()
        .read_line(&mut pasted_line)
        .map_err(|read_error| CliError::Auth(format!("failed to read pasted URL: {read_error}")))?;
    parse_query(query_of(pasted_line.trim()))
}

/// Accepts a full URL, a bare query string, or a URL fragment-free path with a query.
fn query_of(pasted: &str) -> &str {
    let without_fragment = pasted.split_once('#').map_or(pasted, |(head, _)| head);
    without_fragment
        .split_once('?')
        .map_or(without_fragment, |(_, query)| query)
}

/// Prefers a loopback-only bind, but macOS denies non-root binds to ports below 1024 on a
/// specific address while allowing them on the wildcard address, and a portless `https://`
/// redirect URI means port 443. So a loopback permission failure retries on the wildcard
/// address. The listener is one-shot and state-checked, so the wider bind only widens exposure
/// to a denial-of-service on a single login attempt.
async fn bind_callback_listener(port: u16) -> Result<TcpListener, CliError> {
    let loopback_error = match TcpListener::bind(("127.0.0.1", port)).await {
        Ok(listener) => return Ok(listener),
        Err(bind_error) => bind_error,
    };
    if loopback_error.kind() == ErrorKind::PermissionDenied
        && let Ok(listener) = TcpListener::bind(("0.0.0.0", port)).await
    {
        return Ok(listener);
    }
    Err(CliError::Network(format!(
        "cannot bind local port {port} for the OAuth redirect: {loopback_error} — if the port \
         is busy or privileged on this machine, re-run with --paste"
    )))
}

async fn accept_callback<CallbackValue>(
    listener: &TcpListener,
    acceptor: Option<&TlsAcceptor>,
    callback_path: &str,
    parse_query: &impl Fn(&str) -> Result<CallbackValue, CliError>,
) -> Result<CallbackValue, CliError> {
    loop {
        let (tcp_stream, _peer_addr) = listener
            .accept()
            .await
            .map_err(|accept_error| CliError::Network(format!("accept failed: {accept_error}")))?;
        let outcome = match acceptor {
            // A failed handshake is typically the browser's cert-warning probe connection:
            // ignore it and keep accepting rather than aborting the whole login attempt.
            Some(tls_acceptor) => match tls_acceptor.accept(tcp_stream).await {
                Ok(tls_stream) => serve_connection(tls_stream, callback_path, parse_query).await,
                Err(_) => None,
            },
            None => serve_connection(tcp_stream, callback_path, parse_query).await,
        };
        if let Some(callback_result) = outcome {
            return callback_result;
        }
    }
}

/// Answers one connection. `None` means it was not the OAuth callback (a probe, a favicon
/// request, a stalled socket) and the caller should keep listening.
async fn serve_connection<Stream, CallbackValue>(
    mut stream: Stream,
    callback_path: &str,
    parse_query: &impl Fn(&str) -> Result<CallbackValue, CliError>,
) -> Option<Result<CallbackValue, CliError>>
where
    Stream: AsyncRead + AsyncWrite + Unpin,
{
    let request_head =
        tokio::time::timeout(CONNECTION_READ_TIMEOUT, read_request_head(&mut stream))
            .await
            .ok()?
            .ok()?;
    let request_target = request_line_target(&request_head)?;
    let (request_path, query) = request_target
        .split_once('?')
        .unwrap_or((request_target, ""));

    if request_path != callback_path {
        let _ = stream.write_all(NOT_FOUND_RESPONSE).await;
        return None;
    }

    let callback_result = parse_query(query);
    let _ = stream
        .write_all(callback_response(&callback_result).as_bytes())
        .await;
    let _ = stream.shutdown().await;
    Some(callback_result)
}

// ring's provider is deprecated only for lacking post-quantum key exchange, which a throwaway
// certificate for one local redirect does not need; the default provider (aws-lc) would add a C
// toolchain requirement to every build.
#[expect(deprecated)]
fn build_loopback_tls_acceptor(host: &str) -> Result<TlsAcceptor, CliError> {
    let certified_key = rcgen::generate_simple_self_signed(vec![
        host.to_string(),
        "127.0.0.1".into(),
        "localhost".into(),
    ])
    .map_err(|cert_error| {
        CliError::Auth(format!("cannot generate loopback TLS cert: {cert_error}"))
    })?;
    let cert_der: CertificateDer<'static> = certified_key.cert.der().clone();
    let key_der: PrivateKeyDer<'static> = PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(
        certified_key.key_pair.serialize_der(),
    ));

    let crypto_provider = Arc::new(rustls::crypto::ring::default_provider());
    let server_config = rustls::ServerConfig::builder_with_provider(crypto_provider)
        .with_safe_default_protocol_versions()
        .map_err(|config_error| {
            CliError::Auth(format!(
                "cannot select TLS protocol versions: {config_error}"
            ))
        })?
        .with_no_client_auth()
        .with_single_cert(vec![cert_der], key_der)
        .map_err(|config_error| {
            CliError::Auth(format!("cannot build loopback TLS config: {config_error}"))
        })?;

    Ok(TlsAcceptor::from(Arc::new(server_config)))
}

const MAX_REQUEST_HEAD_BYTES: usize = 8192;

async fn read_request_head<Stream: AsyncRead + Unpin>(
    stream: &mut Stream,
) -> std::io::Result<String> {
    let mut buffer = Vec::new();
    let mut chunk = [0_u8; 512];
    loop {
        let bytes_read = stream.read(&mut chunk).await?;
        if bytes_read == 0 {
            return Err(std::io::Error::new(
                ErrorKind::UnexpectedEof,
                "connection closed before request head",
            ));
        }
        buffer.extend_from_slice(&chunk[..bytes_read]);
        if buffer.windows(4).any(|window| window == b"\r\n\r\n")
            || buffer.len() >= MAX_REQUEST_HEAD_BYTES
        {
            break;
        }
    }
    Ok(String::from_utf8_lossy(&buffer).into_owned())
}

fn request_line_target(request_head: &str) -> Option<&str> {
    request_head.lines().next()?.split_whitespace().nth(1)
}

const NOT_FOUND_RESPONSE: &[u8] =
    b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";

/// Only these two fixed strings are ever shown, so a malicious `?error=` or `?code=` value can't
/// be reflected into the response.
fn callback_response_body<CallbackValue>(
    callback_result: &Result<CallbackValue, CliError>,
) -> &'static str {
    match callback_result {
        Ok(_) => "<html><body>Login complete \u{2014} return to your terminal.</body></html>",
        Err(_) => "<html><body>Login failed \u{2014} return to your terminal.</body></html>",
    }
}

fn callback_response<CallbackValue>(callback_result: &Result<CallbackValue, CliError>) -> String {
    let body = callback_response_body(callback_result);
    format!(
        "HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loopback_target_recognizes_local_redirect_uris() {
        assert_eq!(
            loopback_target("http://localhost:8765/callback"),
            Some(LoopbackTarget {
                tls: false,
                host: "localhost".into(),
                port: 8765,
                path: "/callback".into(),
            })
        );
        assert_eq!(
            loopback_target("https://redirect.localtest.me/oauth/done"),
            Some(LoopbackTarget {
                tls: true,
                host: "redirect.localtest.me".into(),
                port: 443,
                path: "/oauth/done".into(),
            })
        );
    }

    #[test]
    fn loopback_target_rejects_remote_redirect_uris() {
        assert_eq!(loopback_target("https://example.com/callback"), None);
        assert_eq!(loopback_target("myapp://callback"), None);
        assert_eq!(loopback_target("not a url"), None);
    }

    #[test]
    fn query_of_accepts_urls_and_bare_queries() {
        assert_eq!(
            query_of("https://localhost/callback?code=abc&state=xyz"),
            "code=abc&state=xyz"
        );
        assert_eq!(query_of("code=abc&state=xyz"), "code=abc&state=xyz");
        assert_eq!(query_of("https://x/cb?code=abc#frag"), "code=abc");
    }

    #[tokio::test]
    async fn plain_http_listener_returns_the_parsed_callback_and_ignores_other_paths() {
        let listener = TcpListener::bind(("127.0.0.1", 0)).await.unwrap();
        let port = listener.local_addr().unwrap().port();
        let accept = tokio::spawn(async move {
            accept_callback(&listener, None, "/callback", &|query: &str| {
                Ok::<_, CliError>(query.to_string())
            })
            .await
        });

        let http = reqwest::Client::new();
        let stray = http
            .get(format!("http://127.0.0.1:{port}/favicon.ico"))
            .send()
            .await
            .unwrap();
        assert_eq!(stray.status(), 404);
        let landed = http
            .get(format!("http://127.0.0.1:{port}/callback?code=abc&state=s"))
            .send()
            .await
            .unwrap();
        assert!(landed.text().await.unwrap().contains("Login complete"));
        assert_eq!(accept.await.unwrap().unwrap(), "code=abc&state=s");
    }

    #[test]
    fn callback_response_body_never_reflects_query_values() {
        let denied = callback_response_body(&Err::<String, _>(CliError::Auth(
            "authorization denied: access_denied".into(),
        )));
        assert!(denied.contains("Login failed"));
        assert!(!denied.contains("access_denied"));
    }
}
