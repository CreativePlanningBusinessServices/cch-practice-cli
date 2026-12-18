use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use serde_json::Value;

use crate::auth::TokenProvider;
use crate::error::CliError;

const MAX_ATTEMPTS: u32 = 4;
const BASE_BACKOFF_MILLIS: u64 = 500;
const MAX_RATE_LIMIT_WAIT_SECONDS: u64 = 60;

/// The two header names the gateway reads the subscription (integrator) key from, depending on
/// the API. Requests to a path outside the catalog send both.
pub const KEY_HEADERS: [&str; 2] = ["IntegratorKey", "Ocp-Apim-Subscription-Key"];

pub struct PracticeClient {
    http: reqwest::Client,
    base: String,
    tokens: Arc<dyn TokenProvider>,
    integrator_key: String,
}

pub enum RequestBody {
    Json(Value),
    Raw {
        bytes: Vec<u8>,
        content_type: String,
    },
    Multipart(Vec<FormPart>),
}

pub struct FormPart {
    pub name: String,
    pub value: FormValue,
}

pub enum FormValue {
    Text(String),
    File { path: PathBuf, bytes: Vec<u8> },
}

pub struct RequestSpec<'spec> {
    pub method: reqwest::Method,
    /// Absolute URL, or a path joined to the client's base URL.
    pub url: &'spec str,
    /// Header names to carry the integrator key.
    pub key_headers: &'spec [&'spec str],
    pub headers: &'spec [(String, String)],
    pub body: Option<&'spec RequestBody>,
}

#[derive(Debug)]
pub struct ApiResponse {
    pub status: u16,
    pub content_type: Option<String>,
    pub bytes: Vec<u8>,
}

impl ApiResponse {
    /// The body as JSON, when it is JSON.
    #[must_use]
    pub fn json(&self) -> Option<Value> {
        serde_json::from_slice(&self.bytes).ok()
    }
}

impl PracticeClient {
    #[must_use]
    pub fn new(
        http: reqwest::Client,
        base: &str,
        tokens: Arc<dyn TokenProvider>,
        integrator_key: String,
    ) -> PracticeClient {
        PracticeClient {
            http,
            base: base.trim_end_matches('/').to_string(),
            tokens,
            integrator_key,
        }
    }

    #[must_use]
    pub fn base(&self) -> &str {
        &self.base
    }

    /// Sends an authenticated request and returns the raw success response.
    ///
    /// A 401 invalidates the cached token and retries once with a fresh one. A 429 is retried
    /// after the wait the gateway asks for. A 5xx is retried with backoff only for methods that
    /// are safe to repeat, so a failed write is never silently sent twice.
    ///
    /// # Errors
    ///
    /// Returns any error from the token provider when it cannot supply an access token (usually
    /// [`CliError::Auth`]). Returns [`CliError::Network`] if the request cannot be sent or the
    /// response body cannot be read, and [`CliError::Api`] for a non-success status that remains
    /// after retries.
    pub async fn send(&self, spec: &RequestSpec<'_>) -> Result<ApiResponse, CliError> {
        let url = resolve_url(&self.base, spec.url);
        let retry_server_errors = is_safe_to_repeat(&spec.method);
        let mut reauthorized = false;
        let mut attempt = 0;
        loop {
            attempt += 1;
            let token = self.tokens.access_token().await?;
            let response = self
                .build_request(&url, spec, &token)?
                .send()
                .await
                .map_err(|send_error| {
                    CliError::Network(format!("request to {url} failed: {send_error}"))
                })?;
            let status = response.status();
            let content_type = header_text(&response, "content-type");
            let retry_after = header_text(&response, "retry-after")
                .and_then(|seconds| seconds.parse::<u64>().ok());
            let bytes = response.bytes().await.map_err(|read_error| {
                CliError::Network(format!("reading response from {url} failed: {read_error}"))
            })?;

            if status.is_success() {
                if let Some(message) = request_error_page(content_type.as_deref(), &bytes) {
                    return Err(CliError::Api {
                        status: status.as_u16(),
                        message,
                        details: vec![],
                        correlation_id: None,
                    });
                }
                return Ok(ApiResponse {
                    status: status.as_u16(),
                    content_type,
                    bytes: bytes.to_vec(),
                });
            }
            let can_retry = attempt < MAX_ATTEMPTS;
            if status.as_u16() == 401 && !reauthorized && can_retry {
                self.tokens.invalidate();
                reauthorized = true;
                continue;
            }
            let raw = String::from_utf8_lossy(&bytes).into_owned();
            if status.as_u16() == 429 && can_retry {
                let wait_seconds = retry_after.or_else(|| rate_limit_wait_seconds(&raw));
                tokio::time::sleep(backoff(attempt, wait_seconds)).await;
                continue;
            }
            if status.is_server_error() && retry_server_errors && can_retry {
                tokio::time::sleep(backoff(attempt, retry_after)).await;
                continue;
            }
            return Err(api_error(status.as_u16(), raw));
        }
    }

    fn build_request(
        &self,
        url: &str,
        spec: &RequestSpec<'_>,
        token: &str,
    ) -> Result<reqwest::RequestBuilder, CliError> {
        let mut request = self
            .http
            .request(spec.method.clone(), url)
            .bearer_auth(token);
        let key_value = reqwest::header::HeaderValue::from_str(&self.integrator_key)
            .map_err(|_| {
                CliError::Auth(
                    "the stored integrator key contains characters that cannot be sent in a header; run `cch-practice-cli account add` again"
                        .into(),
                )
            })?;
        for key_header in spec.key_headers {
            request = request.header(*key_header, key_value.clone());
        }
        request = match spec.body {
            None => request,
            Some(RequestBody::Json(json_body)) => request.json(json_body),
            Some(RequestBody::Raw {
                bytes,
                content_type,
            }) => {
                let content_type_value = reqwest::header::HeaderValue::from_str(content_type)
                    .map_err(|_| {
                        CliError::Usage(format!("invalid --content-type '{content_type}'"))
                    })?;
                request
                    .header("content-type", content_type_value)
                    .body(bytes.clone())
            }
            Some(RequestBody::Multipart(parts)) => request.multipart(multipart_form(parts)),
        };
        // Caller headers go last so they can override the defaults above.
        for (name, value) in spec.headers {
            let header_name = reqwest::header::HeaderName::from_bytes(name.as_bytes())
                .map_err(|_| CliError::Usage(format!("invalid header name '{name}'")))?;
            let header_value = reqwest::header::HeaderValue::from_str(value)
                .map_err(|_| CliError::Usage(format!("invalid value for header '{name}'")))?;
            request = request.header(header_name, header_value);
        }
        Ok(request)
    }
}

fn multipart_form(parts: &[FormPart]) -> reqwest::multipart::Form {
    parts
        .iter()
        .fold(reqwest::multipart::Form::new(), |form, part| {
            match &part.value {
                FormValue::Text(text) => form.text(part.name.clone(), text.clone()),
                FormValue::File { path, bytes } => {
                    let file_name = match path.file_name() {
                        Some(name) => name.to_string_lossy().into_owned(),
                        None => String::new(),
                    };
                    form.part(
                        part.name.clone(),
                        reqwest::multipart::Part::bytes(bytes.clone()).file_name(file_name),
                    )
                }
            }
        })
}

fn is_safe_to_repeat(method: &reqwest::Method) -> bool {
    [
        reqwest::Method::GET,
        reqwest::Method::HEAD,
        reqwest::Method::OPTIONS,
    ]
    .contains(method)
}

fn header_text(response: &reqwest::Response, name: &str) -> Option<String> {
    response
        .headers()
        .get(name)
        .and_then(|value| value.to_str().ok())
        .map(str::to_string)
}

fn backoff(attempt: u32, requested_seconds: Option<u64>) -> Duration {
    match requested_seconds {
        Some(seconds) => Duration::from_secs(seconds.min(MAX_RATE_LIMIT_WAIT_SECONDS)),
        None => Duration::from_millis(BASE_BACKOFF_MILLIS * 2u64.pow(attempt - 1)),
    }
}

/// The gateway's throttling body reads "Rate limit is exceeded. Try again in N seconds." and
/// carries no `Retry-After` header.
fn rate_limit_wait_seconds(raw_body: &str) -> Option<u64> {
    let (_, after_marker) = raw_body.split_once("Try again in ")?;
    after_marker
        .split(|character: char| !character.is_ascii_digit())
        .next()?
        .parse()
        .ok()
}

/// The older services (`/api/*Service`) answer a rejected request, such as one with missing or
/// unusable credentials, with HTTP 200 and an HTML "Request Error" page instead of an error
/// status. Returns that page's message so the caller can report a failure rather than print the
/// page as if it were a result.
fn request_error_page(content_type: Option<&str>, body: &[u8]) -> Option<String> {
    if !content_type.is_some_and(|kind| kind.starts_with("text/html")) {
        return None;
    }
    let page = std::str::from_utf8(body).ok()?;
    if !page.contains("<title>Request Error</title>") {
        return None;
    }
    let after_heading = page.split_once("Request Error</p>")?.1;
    let paragraph = after_heading.split_once("<p>")?.1.split_once("</p>")?.0;
    let summary = paragraph
        .split_once(" See server logs")
        .map_or(paragraph, |(summary, _)| summary)
        .replace("&amp;", "&")
        .replace("&#39;", "'")
        .replace("&quot;", "\"");
    Some(format!(
        "CCH answered HTTP 200 with a Request Error page: {}",
        summary.trim()
    ))
}

fn resolve_url(base: &str, path: &str) -> String {
    if path.starts_with("https://") || path.starts_with("http://") {
        path.to_string()
    } else if path.starts_with('/') {
        format!("{base}{path}")
    } else {
        format!("{base}/{path}")
    }
}

/// CCH services disagree on the error shape (`message`, `Message`, `ErrorMessage`,
/// `error.message`, an RFC 7807 `title`), so the message is the first of those that exists and
/// the whole JSON body rides along in `details`.
fn api_error(status: u16, raw: String) -> CliError {
    let Ok(body) = serde_json::from_str::<Value>(&raw) else {
        return CliError::Api {
            status,
            message: raw,
            details: vec![],
            correlation_id: None,
        };
    };
    let text_at = |pointer: &str| {
        body.pointer(pointer)
            .and_then(Value::as_str)
            .map(str::to_string)
    };
    let message = [
        "/message",
        "/Message",
        "/ErrorMessage",
        "/error/message",
        "/error_description",
        "/title",
    ]
    .into_iter()
    .find_map(text_at)
    .unwrap_or_else(|| raw.clone());
    let correlation_id = [
        "/correlationId",
        "/CorrelationId",
        "/activityId",
        "/traceId",
    ]
    .into_iter()
    .find_map(text_at);
    CliError::Api {
        status,
        message,
        details: vec![body],
        correlation_id,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rate_limit_wait_is_read_from_the_gateway_message() {
        let body = r#"{ "statusCode": 429, "message": "Rate limit is exceeded. Try again in 17 seconds." }"#;
        assert_eq!(rate_limit_wait_seconds(body), Some(17));
        assert_eq!(rate_limit_wait_seconds("Too many requests"), None);
    }

    #[test]
    fn backoff_honors_the_requested_wait_but_caps_it() {
        assert_eq!(backoff(1, Some(5)), Duration::from_secs(5));
        assert_eq!(backoff(1, Some(900)), Duration::from_mins(1));
        assert_eq!(backoff(3, None), Duration::from_secs(2));
    }

    #[test]
    fn api_error_finds_the_message_in_each_known_shape() {
        for (raw, expected) in [
            (
                r#"{"statusCode":401,"message":"Access denied"}"#,
                "Access denied",
            ),
            (
                r#"{"Message":"The request is invalid."}"#,
                "The request is invalid.",
            ),
            (
                r#"{"ErrorId":"27623","ErrorMessage":"No Client found","CorrelationId":"c-2"}"#,
                "No Client found",
            ),
            (r#"{"error":{"code":"X","message":"nested"}}"#, "nested"),
            (
                r#"{"title":"One or more validation errors occurred."}"#,
                "One or more validation errors occurred.",
            ),
            ("plain text failure", "plain text failure"),
        ] {
            let CliError::Api { message, .. } = api_error(400, raw.to_string()) else {
                panic!("expected an api error");
            };
            assert_eq!(message, expected);
        }
    }

    #[test]
    fn api_error_keeps_the_body_and_correlation_id() {
        let raw = r#"{"status":"error","message":"boom","correlationId":"c-1"}"#;
        let CliError::Api {
            details,
            correlation_id,
            ..
        } = api_error(500, raw.to_string())
        else {
            panic!("expected an api error");
        };
        assert_eq!(correlation_id.as_deref(), Some("c-1"));
        assert_eq!(details[0]["status"], "error");
    }

    #[test]
    fn request_error_page_is_recognized_and_summarized() {
        let page = "<html><head><title>Request Error</title></head><body><div id=\"content\">\
            <p class=\"heading1\">Request Error</p>\
            <p>The server encountered an error processing the request. The exception message is \
            &#39;Object reference not set to an instance of an object.&#39;. See server logs for \
            more details. The exception stack trace is: </p><p>at Some.Internal.Frame()</p>\
            </div></body></html>";
        let message = request_error_page(Some("text/html"), page.as_bytes()).unwrap();
        assert!(message.contains("Request Error page"));
        assert!(message.contains("'Object reference not set to an instance of an object.'"));
        assert!(!message.contains("Some.Internal.Frame"));
    }

    #[test]
    fn ordinary_html_and_json_bodies_are_not_request_error_pages() {
        assert!(
            request_error_page(Some("text/html"), b"<html><body>hello</body></html>").is_none()
        );
        assert!(
            request_error_page(
                Some("application/json"),
                b"{\"note\":\"<title>Request Error</title>\"}"
            )
            .is_none()
        );
        assert!(request_error_page(None, b"<title>Request Error</title>").is_none());
    }

    #[test]
    fn only_read_methods_are_safe_to_repeat() {
        assert!(is_safe_to_repeat(&reqwest::Method::GET));
        assert!(!is_safe_to_repeat(&reqwest::Method::POST));
        assert!(!is_safe_to_repeat(&reqwest::Method::PUT));
        assert!(!is_safe_to_repeat(&reqwest::Method::DELETE));
    }
}
