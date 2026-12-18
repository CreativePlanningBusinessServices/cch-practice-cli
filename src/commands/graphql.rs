use serde_json::{Value, json};

use crate::catalog::Api;
use crate::client::{PracticeClient, RequestBody, RequestSpec};
use crate::commands::render_response;
use crate::error::CliError;

/// Posts a GraphQL document to a GraphQL-type API and returns the response body.
///
/// A GraphQL server answers 200 even when the document fails, so errors arrive in the returned
/// body's `errors` array rather than as a [`CliError::Api`].
///
/// # Errors
///
/// Returns any error from the request (see [`PracticeClient::send`]).
pub async fn query(
    client: &PracticeClient,
    api: &Api,
    document: &str,
    variables: Option<Value>,
    operation_name: Option<&str>,
) -> Result<Value, CliError> {
    let mut payload = json!({"query": document});
    if let Some(variable_values) = variables {
        payload["variables"] = variable_values;
    }
    if let Some(name) = operation_name {
        payload["operationName"] = json!(name);
    }
    let body = RequestBody::Json(payload);
    let response = client
        .send(&RequestSpec {
            method: reqwest::Method::POST,
            url: &api.base_url(client.base()),
            key_headers: &[api.key_header.as_str()],
            headers: &[],
            body: Some(&body),
        })
        .await?;
    render_response(&response, None)
}
