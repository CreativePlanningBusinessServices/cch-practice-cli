use std::path::Path;

use serde_json::Value;

use crate::client::{KEY_HEADERS, PracticeClient, RequestBody, RequestSpec};
use crate::commands::render_response;
use crate::error::CliError;

/// Sends an arbitrary request to the gateway: `path` is joined to the API base unless it is an
/// absolute URL. The integrator key goes out under both header names the gateway uses, since the
/// path may belong to an API the catalog does not know.
///
/// # Errors
///
/// Returns [`CliError::Usage`] if the URL is not valid or the output file cannot be written, and
/// any error from the request (see [`PracticeClient::send`]).
pub async fn call(
    client: &PracticeClient,
    method: reqwest::Method,
    path: &str,
    query: &[(String, String)],
    headers: &[(String, String)],
    body: Option<RequestBody>,
    output: Option<&Path>,
) -> Result<Value, CliError> {
    let unparsed = if path.starts_with("https://") || path.starts_with("http://") {
        path.to_string()
    } else {
        format!("{}/{}", client.base(), path.trim_start_matches('/'))
    };
    let mut url = url::Url::parse(&unparsed).map_err(|parse_error| {
        CliError::Usage(format!("invalid request URL '{unparsed}': {parse_error}"))
    })?;
    if !query.is_empty() {
        url.query_pairs_mut().extend_pairs(query);
    }
    let response = client
        .send(&RequestSpec {
            method,
            url: url.as_str(),
            key_headers: &KEY_HEADERS,
            headers,
            body: body.as_ref(),
        })
        .await?;
    render_response(&response, output)
}
