use std::collections::BTreeMap;
use std::path::PathBuf;

use serde_json::Value;

use crate::catalog::{Api, Operation};
use crate::client::{PracticeClient, RequestBody, RequestSpec};
use crate::commands::render_response;
use crate::error::CliError;

#[derive(Default)]
pub struct CallArgs {
    /// Values for the operation's path, query and header parameters, keyed by parameter flag.
    pub values: BTreeMap<String, String>,
    pub extra_query: Vec<(String, String)>,
    pub headers: Vec<(String, String)>,
    pub body: Option<RequestBody>,
    pub output: Option<PathBuf>,
}

/// Calls one catalogued operation and returns its response shaped for stdout (see
/// [`render_response`]).
///
/// # Errors
///
/// Returns [`CliError::Usage`] if a required parameter is missing or the method is not valid,
/// any error from the request (see [`PracticeClient::send`]), and [`CliError::Usage`] if the
/// output file cannot be written.
pub async fn call(
    client: &PracticeClient,
    api: &Api,
    operation: &Operation,
    args: CallArgs,
) -> Result<Value, CliError> {
    let url = operation.build_url(api, client.base(), &args.values, &args.extra_query)?;
    let method = reqwest::Method::from_bytes(operation.method.as_bytes())
        .map_err(|_| CliError::Usage(format!("unsupported HTTP method '{}'", operation.method)))?;
    // Declared headers first, so an explicit --header can still override one.
    let mut headers = operation.header_values(&args.values)?;
    headers.extend(args.headers.iter().cloned());
    let response = client
        .send(&RequestSpec {
            method,
            url: &url,
            key_headers: &[api.key_header.as_str()],
            headers: &headers,
            body: args.body.as_ref(),
        })
        .await?;
    render_response(&response, args.output.as_deref())
}
