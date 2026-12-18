use serde_json::{Value, json};

use crate::catalog::{Api, ApiKind, Catalog, Operation, Param, normalize};
use crate::error::CliError;

/// Lists every API in the catalog with its operation count. `listed` is false for the APIs the
/// developer portal serves without showing them on its APIs page.
#[must_use]
pub fn list(catalog: &Catalog) -> Value {
    let apis: Vec<Value> = catalog.apis.iter().map(api_summary).collect();
    let listed_count = catalog.apis.iter().filter(|api| api.listed).count();
    json!({
        "apiCount": catalog.apis.len(),
        "listedApiCount": listed_count,
        "unlistedApiCount": catalog.apis.len() - listed_count,
        "operationCount": catalog.operation_count(),
        "apis": apis,
    })
}

/// Lists one API's operations, optionally only those whose name, title or path contains
/// `search` (case-insensitive).
///
/// # Errors
///
/// Returns [`CliError::Usage`] if `api_name` is not a known API.
pub fn ops(catalog: &Catalog, api_name: &str, search: Option<&str>) -> Result<Value, CliError> {
    let api = catalog.require_api(api_name)?;
    let operations: Vec<Value> = api
        .operations
        .iter()
        .filter(|operation| search.is_none_or(|text| operation_matches(operation, text)))
        .map(operation_summary)
        .collect();
    let mut result = api_summary(api);
    result["operations"] = json!(operations);
    if api.kind == ApiKind::GraphQl {
        result["note"] = json!(format!(
            "GraphQL API: run `cch-practice-cli {} query --query '<document>'`",
            api.slug
        ));
    }
    Ok(result)
}

/// Describes one operation: its request line, parameters, body types, the command to run it and
/// the developer-portal page that documents its request and response schemas.
///
/// # Errors
///
/// Returns [`CliError::Usage`] if the API or the operation is not known.
pub fn describe(
    catalog: &Catalog,
    api_base: &str,
    api_name: &str,
    operation_name: &str,
) -> Result<Value, CliError> {
    let api = catalog.require_api(api_name)?;
    let operation = api.require_operation(operation_name)?;
    let sample_body: Option<Value> = operation
        .sample_body
        .and_then(|sample| serde_json::from_str(sample).ok());
    Ok(json!({
        "api": api.slug,
        "apiName": api.name,
        "listed": api.listed,
        "operation": operation.slug,
        "portalName": operation.name,
        "title": operation.title,
        "method": operation.method,
        "urlTemplate": format!("{}{}", api.base_url(api_base), operation.url_template),
        "pathParameters": params_json(operation, &operation.template_params),
        "queryParameters": params_json(operation, &operation.query_params),
        "headerParameters": params_json(operation, &operation.header_params),
        "requestBody": operation.body,
        "sampleRequestBody": sample_body,
        "subscriptionKeyHeader": api.key_header,
        "command": example_command(api, operation),
        "documentation": operation.portal_url(api),
    }))
}

/// Finds operations across every API whose name, title or path contains `text`
/// (case-insensitive).
#[must_use]
pub fn search(catalog: &Catalog, text: &str) -> Value {
    let matches: Vec<Value> = catalog
        .apis
        .iter()
        .flat_map(|api| {
            api.operations
                .iter()
                .filter(|operation| operation_matches(operation, text))
                .map(|operation| {
                    let mut summary = operation_summary(operation);
                    summary["api"] = json!(api.slug);
                    summary
                })
        })
        .collect();
    json!({"query": text, "count": matches.len(), "operations": matches})
}

fn api_summary(api: &Api) -> Value {
    json!({
        "api": api.slug,
        "name": api.name,
        "version": api.version,
        "type": match api.kind {
            ApiKind::Http => "http",
            ApiKind::GraphQl => "graphql",
        },
        "basePath": format!("/{}", api.path),
        "listed": api.listed,
        "operationCount": api.operations.len(),
        "description": api.description,
        "documentation": api.portal_url(),
    })
}

fn operation_summary(operation: &Operation) -> Value {
    json!({
        "operation": operation.slug,
        "method": operation.method,
        "path": operation.url_template,
        "title": operation.title,
    })
}

/// Matches on the punctuation-free form too, so `open invoices`, `OpenInvoices` and
/// `open-invoices` all find `Get-open-invoices`.
fn operation_matches(operation: &Operation, text: &str) -> bool {
    let lowered = text.to_ascii_lowercase();
    let squashed = normalize(text);
    [&operation.name, &operation.title, &operation.url_template]
        .into_iter()
        .any(|haystack| {
            haystack.to_ascii_lowercase().contains(&lowered)
                || (!squashed.is_empty() && normalize(haystack).contains(&squashed))
        })
}

fn params_json(operation: &Operation, params: &[Param]) -> Vec<Value> {
    params
        .iter()
        .map(|param| {
            json!({
                "name": param.name,
                "flag": format!("--{}", param.flag),
                "required": param.required || operation.is_path_param(param),
                "type": param.value_type,
            })
        })
        .collect()
}

fn example_command(api: &Api, operation: &Operation) -> String {
    let mut parts = vec![format!("cch-practice-cli {} {}", api.slug, operation.slug)];
    for param in operation.params() {
        if param.required || operation.is_path_param(param) {
            parts.push(format!("--{} <{}>", param.flag, param.name));
        } else {
            parts.push(format!("[--{} <{}>]", param.flag, param.name));
        }
    }
    if operation.body.iter().any(|kind| kind.contains("json")) {
        parts.push("--data '<json>'".to_string());
    } else if operation
        .body
        .iter()
        .any(|kind| kind.starts_with("multipart/"))
    {
        parts.push("--form name=@file".to_string());
    } else if let Some(content_type) = operation.body.first() {
        parts.push(format!("--body-file <file> --content-type {content_type}"));
    }
    parts.join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::catalog;

    #[test]
    fn list_reports_every_api_and_the_total_operation_count() {
        let listing = list(catalog());
        assert_eq!(listing["apiCount"], 64);
        assert_eq!(listing["listedApiCount"], 32);
        assert_eq!(listing["unlistedApiCount"], 32);
        assert_eq!(listing["operationCount"], 1363);
        assert_eq!(listing["apis"][4]["listed"], true);
        assert_eq!(listing["apis"][63]["api"], "workflow-migration");
        assert_eq!(listing["apis"][63]["listed"], false);
        assert_eq!(listing["apis"][4]["api"], "client");
        assert_eq!(listing["apis"][4]["operationCount"], 42);
        assert_eq!(listing["apis"][0]["type"], "graphql");
    }

    #[test]
    fn ops_filters_by_search_text() {
        let all = ops(catalog(), "billing", None).unwrap();
        assert_eq!(all["operations"].as_array().unwrap().len(), 2);
        let filtered = ops(catalog(), "billing", Some("open invoices")).unwrap();
        let operations = filtered["operations"].as_array().unwrap();
        assert_eq!(operations.len(), 1);
        assert_eq!(operations[0]["operation"], "get-open-invoices");
        assert_eq!(operations[0]["method"], "POST");
    }

    #[test]
    fn ops_rejects_an_unknown_api_with_the_valid_names() {
        let Err(CliError::Usage(message)) = ops(catalog(), "nope", None) else {
            panic!("expected a usage error");
        };
        assert!(message.contains("time-capture"));
    }

    #[test]
    fn describe_shows_the_request_line_parameters_and_command() {
        let described = describe(
            catalog(),
            "https://api.cchaxcess.com",
            "client-contact",
            "GetLinkedClients",
        )
        .unwrap();
        assert_eq!(described["method"], "GET");
        assert_eq!(
            described["urlTemplate"],
            "https://api.cchaxcess.com/api/ClientContactService/v1.0/ClientContact/GetLinkedClients/{clientContactGuid}"
        );
        assert_eq!(
            described["pathParameters"][0]["flag"],
            "--client-contact-guid"
        );
        assert_eq!(described["pathParameters"][0]["required"], true);
        assert_eq!(
            described["command"],
            "cch-practice-cli client-contact get-linked-clients --client-contact-guid <clientContactGuid>"
        );
        assert!(
            described["documentation"]
                .as_str()
                .unwrap()
                .ends_with("&operation=Get-linked-clients")
        );
    }

    #[test]
    fn describe_marks_optional_query_parameters_and_json_bodies() {
        let scans = describe(catalog(), "https://x", "data-scan", "get-scans").unwrap();
        assert_eq!(scans["queryParameters"][3]["name"], "taxYear");
        assert_eq!(scans["queryParameters"][3]["type"], "integer");
        assert_eq!(scans["queryParameters"][3]["required"], false);
        assert!(
            scans["command"]
                .as_str()
                .unwrap()
                .contains("[--tax-year <taxYear>]")
        );

        let save = describe(
            catalog(),
            "https://x",
            "time-capture",
            "saves-the-transaction",
        )
        .unwrap();
        assert!(
            save["command"]
                .as_str()
                .unwrap()
                .ends_with("--data '<json>'")
        );
    }

    #[test]
    fn describe_includes_the_sample_request_body_when_the_portal_has_one() {
        let search = describe(catalog(), "https://x", "staff", "search-for-staff").unwrap();
        assert_eq!(search["sampleRequestBody"]["PageSize"], 50);
        assert_eq!(search["sampleRequestBody"]["Filters"][0]["Operator"], 0);

        let extract = describe(catalog(), "https://x", "data-access", "wip-request-v2").unwrap();
        assert_eq!(extract["sampleRequestBody"]["DateType"], 4901);

        let no_body = describe(
            catalog(),
            "https://x",
            "firm",
            "get-all-teams-within-the-firm",
        )
        .unwrap();
        assert!(no_body["sampleRequestBody"].is_null());
    }

    #[test]
    fn describe_covers_header_parameters_and_non_json_bodies() {
        let tasks = describe(
            catalog(),
            "https://x",
            "workflow-integration",
            "get-v1-task",
        )
        .unwrap();
        assert_eq!(tasks["listed"], false);
        assert_eq!(tasks["headerParameters"][0]["name"], "X-Tenant-Id");
        assert_eq!(tasks["headerParameters"][0]["flag"], "--x-tenant-id");
        assert_eq!(tasks["headerParameters"][0]["required"], true);
        assert!(
            tasks["command"]
                .as_str()
                .unwrap()
                .contains("--x-tenant-id <X-Tenant-Id>")
        );

        let scan = describe(
            catalog(),
            "https://x",
            "virus-scan",
            "post-api-filescan-file",
        )
        .unwrap();
        assert!(
            scan["command"]
                .as_str()
                .unwrap()
                .ends_with("--form name=@file")
        );

        let transaction = describe(
            catalog(),
            "https://x",
            "time-capture-transactions",
            "CreateTransaction",
        )
        .unwrap();
        assert_eq!(transaction["method"], "POST");
        assert_eq!(transaction["sampleRequestBody"]["Hours"], 0);
    }

    #[test]
    fn search_spans_every_api() {
        let found = search(catalog(), "RetrieveTransaction");
        let apis: Vec<&str> = found["operations"]
            .as_array()
            .unwrap()
            .iter()
            .map(|operation| operation["api"].as_str().unwrap())
            .collect();
        assert_eq!(apis, ["time-capture", "time-capture-v2"]);
    }
}
