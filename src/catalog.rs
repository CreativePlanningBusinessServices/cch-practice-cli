//! The embedded inventory of every API the developer portal at
//! <https://developers.cchaxcess.com> serves.
//!
//! One file per API lives in `catalog/`, one operation per line, as exported from the developer
//! portal. The APIs listed on the portal's APIs page are in `catalog/`; the ones the portal
//! serves without listing them are in `catalog/unlisted/`. Fields are `|`-separated:
//!
//! ```text
//! @|slug|portalApiId|displayName|version|gatewayPath|type|subscriptionKeyHeader|sub|description
//! name[=portalOperationId]|METHOD|urlTemplate|templateParams|queryParams|headers|body|title
//! ```
//!
//! Parameters are comma-separated `name[*][:type]`, where `*` marks a required one. `body` is a
//! content-type list, or one of the codes in [`expand_body_code`].
//!
//! `catalog/samples.txt` holds the portal's sample request bodies, one per line as
//! `apiSlug|operationName|json`. Their values are placeholders, not real data.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use percent_encoding::{AsciiSet, CONTROLS, utf8_percent_encode};

use crate::account::DEVELOPER_PORTAL;
use crate::error::CliError;

const SOURCES: [&str; 32] = [
    include_str!("../catalog/audit-engagement-v1.txt"),
    include_str!("../catalog/audit-engagement-v2.txt"),
    include_str!("../catalog/auth-login.txt"),
    include_str!("../catalog/auth-session.txt"),
    include_str!("../catalog/client.txt"),
    include_str!("../catalog/client-associate.txt"),
    include_str!("../catalog/client-contact.txt"),
    include_str!("../catalog/client-note.txt"),
    include_str!("../catalog/firm.txt"),
    include_str!("../catalog/data-scan.txt"),
    include_str!("../catalog/document.txt"),
    include_str!("../catalog/event-subscription.txt"),
    include_str!("../catalog/event-notification.txt"),
    include_str!("../catalog/iq.txt"),
    include_str!("../catalog/notification.txt"),
    include_str!("../catalog/data-access.txt"),
    include_str!("../catalog/billing.txt"),
    include_str!("../catalog/mailing-list.txt"),
    include_str!("../catalog/email-invoice.txt"),
    include_str!("../catalog/service-code.txt"),
    include_str!("../catalog/time-capture.txt"),
    include_str!("../catalog/time-capture-v2.txt"),
    include_str!("../catalog/staff.txt"),
    include_str!("../catalog/efile-status.txt"),
    include_str!("../catalog/tax-v1.txt"),
    include_str!("../catalog/tax.txt"),
    include_str!("../catalog/tax-search.txt"),
    include_str!("../catalog/scan-optimizer-signalr.txt"),
    include_str!("../catalog/workflow-firm.txt"),
    include_str!("../catalog/workflow-scheduler.txt"),
    include_str!("../catalog/workflow-task.txt"),
    include_str!("../catalog/workstream.txt"),
];

/// APIs the portal's backend returns to a signed-in developer but does not show on its APIs
/// page: internal, demo and newer services. They are callable by name like the listed ones.
const UNLISTED_SOURCES: [&str; 32] = [
    include_str!("../catalog/unlisted/bbt-pcs-tool.txt"),
    include_str!("../catalog/unlisted/bbt-return-dashboard.txt"),
    include_str!("../catalog/unlisted/bbt-return-manager.txt"),
    include_str!("../catalog/unlisted/bbt-tax-prep.txt"),
    include_str!("../catalog/unlisted/iq-event-manager.txt"),
    include_str!("../catalog/unlisted/iq-internal.txt"),
    include_str!("../catalog/unlisted/licensing.txt"),
    include_str!("../catalog/unlisted/nextgen-data-access.txt"),
    include_str!("../catalog/unlisted/permissions.txt"),
    include_str!("../catalog/unlisted/platform-demo.txt"),
    include_str!("../catalog/unlisted/platform-demo-secondary.txt"),
    include_str!("../catalog/unlisted/practice-internal.txt"),
    include_str!("../catalog/unlisted/practice-invoicing.txt"),
    include_str!("../catalog/unlisted/time-capture-transactions.txt"),
    include_str!("../catalog/unlisted/practice-workflow.txt"),
    include_str!("../catalog/unlisted/privileges.txt"),
    include_str!("../catalog/unlisted/profile.txt"),
    include_str!("../catalog/unlisted/publisher.txt"),
    include_str!("../catalog/unlisted/quickstart.txt"),
    include_str!("../catalog/unlisted/realm.txt"),
    include_str!("../catalog/unlisted/staff-graphql.txt"),
    include_str!("../catalog/unlisted/tax-forms-usage.txt"),
    include_str!("../catalog/unlisted/tax-k1.txt"),
    include_str!("../catalog/unlisted/tax-prep.txt"),
    include_str!("../catalog/unlisted/virus-scan.txt"),
    include_str!("../catalog/unlisted/scan-optimizer.txt"),
    include_str!("../catalog/unlisted/scan-optimizer-v2.txt"),
    include_str!("../catalog/unlisted/scan-optimizer-signalr-hub.txt"),
    include_str!("../catalog/unlisted/scan-optimizer-signalr-negotiate.txt"),
    include_str!("../catalog/unlisted/wksupport.txt"),
    include_str!("../catalog/unlisted/workflow-integration.txt"),
    include_str!("../catalog/unlisted/workflow-migration.txt"),
];

const SAMPLES: &str = include_str!("../catalog/samples.txt");

/// Flags every generated operation command adds on top of the operation's own parameters. No
/// parameter flag may equal one of these.
pub const RESERVED_FLAGS: [&str; 11] = [
    "query",
    "header",
    "data",
    "form",
    "body-file",
    "content-type",
    "output",
    "account",
    "pretty",
    "help",
    "version",
];

#[derive(Debug)]
pub struct Catalog {
    pub apis: Vec<Api>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApiKind {
    Http,
    GraphQl,
}

#[derive(Debug)]
pub struct Api {
    pub slug: String,
    pub portal_id: String,
    pub name: String,
    pub version: Option<String>,
    /// Gateway path prefix, without leading or trailing slash (e.g. `api/ClientService`).
    pub path: String,
    pub kind: ApiKind,
    /// Header the gateway reads the subscription (integrator) key from.
    pub key_header: String,
    pub subscription_required: bool,
    /// Whether the portal shows this API on its APIs page.
    pub listed: bool,
    pub description: String,
    pub operations: Vec<Operation>,
}

#[derive(Debug)]
pub struct Operation {
    /// Operation name as the developer portal spells it.
    pub name: String,
    /// The portal's operation id; differs from `name` only where the portal uses opaque ids.
    pub portal_id: String,
    /// Kebab-case name used on the command line.
    pub slug: String,
    pub method: String,
    pub url_template: String,
    pub template_params: Vec<Param>,
    pub query_params: Vec<Param>,
    /// Request headers the operation declares beyond authentication and content type.
    pub header_params: Vec<Param>,
    /// Request content types; empty when the operation takes no body.
    pub body: Vec<String>,
    pub title: String,
    /// The portal's sample request body as JSON text, where it publishes a compact one.
    pub sample_body: Option<&'static str>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Param {
    pub name: String,
    /// Long flag name on the command line, without the leading dashes.
    pub flag: String,
    pub required: bool,
    pub value_type: String,
}

/// The parsed catalog, built once per process.
#[must_use]
pub fn catalog() -> &'static Catalog {
    static CATALOG: OnceLock<Catalog> = OnceLock::new();
    CATALOG.get_or_init(|| {
        let listed = SOURCES.iter().filter_map(|source| parse_api(source, true));
        let unlisted = UNLISTED_SOURCES
            .iter()
            .filter_map(|source| parse_api(source, false));
        let mut apis: Vec<Api> = listed.chain(unlisted).collect();
        for (api_slug, operation_name, sample) in sample_lines() {
            let operation = apis
                .iter_mut()
                .find(|api| api.slug == api_slug)
                .and_then(|api| {
                    api.operations
                        .iter_mut()
                        .find(|operation| operation.name == operation_name)
                });
            if let Some(operation) = operation {
                operation.sample_body = Some(sample);
            }
        }
        Catalog { apis }
    })
}

fn sample_lines() -> impl Iterator<Item = (&'static str, &'static str, &'static str)> {
    SAMPLES.lines().filter_map(|line| {
        let mut fields = line.splitn(3, '|');
        Some((fields.next()?, fields.next()?, fields.next()?))
    })
}

impl Catalog {
    #[must_use]
    pub fn find_api(&self, name: &str) -> Option<&Api> {
        let wanted = normalize(name);
        self.apis.iter().find(|api| normalize(&api.slug) == wanted)
    }

    /// Looks up an API by slug.
    ///
    /// # Errors
    ///
    /// Returns [`CliError::Usage`] listing the valid slugs when `name` matches none.
    pub fn require_api(&self, name: &str) -> Result<&Api, CliError> {
        self.find_api(name).ok_or_else(|| {
            let slugs: Vec<&str> = self.apis.iter().map(|api| api.slug.as_str()).collect();
            CliError::Usage(format!(
                "unknown API '{name}'; valid APIs are: {}",
                slugs.join(", ")
            ))
        })
    }

    #[must_use]
    pub fn operation_count(&self) -> usize {
        self.apis.iter().map(|api| api.operations.len()).sum()
    }
}

impl Api {
    /// Finds an operation by its command-line slug, its portal name or its portal id, ignoring
    /// case and punctuation (`GetV21Task`, `get-v21-task` and `getv21task` are the same).
    #[must_use]
    pub fn find_operation(&self, name: &str) -> Option<&Operation> {
        let wanted = normalize(name);
        self.operations.iter().find(|operation| {
            normalize(&operation.name) == wanted || normalize(&operation.portal_id) == wanted
        })
    }

    /// Looks up an operation as [`Api::find_operation`] does.
    ///
    /// # Errors
    ///
    /// Returns [`CliError::Usage`] with the closest slugs when `name` matches none.
    pub fn require_operation(&self, name: &str) -> Result<&Operation, CliError> {
        self.find_operation(name).ok_or_else(|| {
            let wanted = normalize(name);
            let mut suggestions: Vec<&str> = self
                .operations
                .iter()
                .filter(|operation| normalize(&operation.name).contains(&wanted))
                .map(|operation| operation.slug.as_str())
                .take(8)
                .collect();
            let hint = if suggestions.is_empty() {
                format!("run `cch-practice-cli api ops {}`", self.slug)
            } else {
                suggestions.sort_unstable();
                format!("did you mean: {}", suggestions.join(", "))
            };
            CliError::Usage(format!(
                "unknown operation '{name}' for API '{}'; {hint}",
                self.slug
            ))
        })
    }

    /// Absolute URL of the API root on the gateway. Versioned APIs put the version in a path
    /// segment after the API path.
    #[must_use]
    pub fn base_url(&self, api_base: &str) -> String {
        match &self.version {
            Some(version) => format!("{api_base}/{}/{version}", self.path),
            None => format!("{api_base}/{}", self.path),
        }
    }

    #[must_use]
    pub fn portal_url(&self) -> String {
        format!("{DEVELOPER_PORTAL}/api-details#api={}", self.portal_id)
    }
}

impl Operation {
    #[must_use]
    pub fn has_body(&self) -> bool {
        !self.body.is_empty()
    }

    #[must_use]
    pub fn portal_url(&self, api: &Api) -> String {
        format!("{}&operation={}", api.portal_url(), self.portal_id)
    }

    /// Every parameter of the operation, in the order its flags are shown.
    pub fn params(&self) -> impl Iterator<Item = &Param> {
        self.template_params
            .iter()
            .chain(&self.query_params)
            .chain(&self.header_params)
    }

    /// The declared request headers that have a value, as `(name, value)` pairs.
    ///
    /// # Errors
    ///
    /// Returns [`CliError::Usage`] if a required header parameter has no value.
    pub fn header_values(
        &self,
        values: &BTreeMap<String, String>,
    ) -> Result<Vec<(String, String)>, CliError> {
        let mut headers = Vec::new();
        for param in &self.header_params {
            match values.get(&param.flag) {
                Some(value) => headers.push((param.name.clone(), value.clone())),
                None if param.required => return Err(missing_param(param)),
                None => {}
            }
        }
        Ok(headers)
    }

    /// Builds the absolute request URL from the template, the parameter values (keyed by each
    /// parameter's flag) and any extra query pairs.
    ///
    /// # Errors
    ///
    /// Returns [`CliError::Usage`] if a required parameter has no value, or the resulting URL is
    /// not valid.
    pub fn build_url(
        &self,
        api: &Api,
        api_base: &str,
        values: &BTreeMap<String, String>,
        extra_query: &[(String, String)],
    ) -> Result<String, CliError> {
        let (path_template, fixed_query) = self
            .url_template
            .split_once('?')
            .unwrap_or((self.url_template.as_str(), ""));

        let mut path = path_template.to_string();
        for param in &self.template_params {
            let placeholder = format!("{{{}}}", param.name);
            if !path.contains(&placeholder) {
                continue;
            }
            let value = values
                .get(&param.flag)
                .ok_or_else(|| missing_param(param))?;
            let encoded = utf8_percent_encode(value, PATH_SEGMENT).to_string();
            path = path.replace(&placeholder, &encoded);
        }

        let mut query: Vec<(String, String)> = Vec::new();
        for pair in fixed_query.split('&').filter(|pair| !pair.is_empty()) {
            let (key, raw_value) = pair.split_once('=').unwrap_or((pair, ""));
            let placeholder_name = raw_value
                .strip_prefix('{')
                .and_then(|rest| rest.strip_suffix('}'));
            match placeholder_name {
                None => query.push((key.to_string(), raw_value.to_string())),
                Some(param_name) => {
                    let param = self
                        .template_params
                        .iter()
                        .find(|param| param.name == param_name);
                    match (param, param.and_then(|param| values.get(&param.flag))) {
                        (_, Some(value)) => query.push((key.to_string(), value.clone())),
                        (Some(template_param), None) => return Err(missing_param(template_param)),
                        (None, None) => {}
                    }
                }
            }
        }
        for param in &self.query_params {
            match values.get(&param.flag) {
                Some(value) => query.push((param.name.clone(), value.clone())),
                None if param.required => return Err(missing_param(param)),
                None => {}
            }
        }
        query.extend(extra_query.iter().cloned());

        let unparsed = format!("{}{path}", api.base_url(api_base));
        let mut url = url::Url::parse(&unparsed).map_err(|parse_error| {
            CliError::Usage(format!("invalid request URL '{unparsed}': {parse_error}"))
        })?;
        if !query.is_empty() {
            url.query_pairs_mut().extend_pairs(&query);
        }
        Ok(url.to_string())
    }
}

// Everything that would end or restructure a path segment, plus `%` so values are never
// double-interpreted.
const PATH_SEGMENT: &AsciiSet = &CONTROLS
    .add(b' ')
    .add(b'"')
    .add(b'#')
    .add(b'%')
    .add(b'/')
    .add(b'<')
    .add(b'>')
    .add(b'?')
    .add(b'`')
    .add(b'{')
    .add(b'}');

fn missing_param(param: &Param) -> CliError {
    CliError::Usage(format!(
        "missing required parameter --{} ({})",
        param.flag, param.name
    ))
}

/// Lowercases and drops everything but letters and digits, so names compare regardless of case,
/// dashes or underscores.
#[must_use]
pub fn normalize(name: &str) -> String {
    name.chars()
        .filter(char::is_ascii_alphanumeric)
        .map(|character| character.to_ascii_lowercase())
        .collect()
}

/// Kebab-cases a portal name: `GetV21Task` becomes `get-v21-task`, `ARChargesRequest-v1` becomes
/// `ar-charges-request-v1`, `$filter` becomes `filter`. A word break falls before an uppercase
/// letter that follows a lowercase letter or digit, and before the last letter of an acronym
/// that runs into a capitalized word.
#[must_use]
pub fn kebab(name: &str) -> String {
    let characters: Vec<char> = name.chars().collect();
    let mut output = String::with_capacity(name.len() + 8);
    for (index, &character) in characters.iter().enumerate() {
        if !character.is_ascii_alphanumeric() {
            if !output.is_empty() && !output.ends_with('-') {
                output.push('-');
            }
            continue;
        }
        if character.is_ascii_uppercase() && index > 0 {
            let previous = characters[index - 1];
            let next_is_lowercase = characters
                .get(index + 1)
                .is_some_and(char::is_ascii_lowercase);
            let after_word = previous.is_ascii_lowercase() || previous.is_ascii_digit();
            let ends_acronym = previous.is_ascii_uppercase() && next_is_lowercase;
            if (after_word || ends_acronym) && !output.ends_with('-') {
                output.push('-');
            }
        }
        output.push(character.to_ascii_lowercase());
    }
    output.trim_end_matches('-').to_string()
}

fn parse_api(source: &str, listed: bool) -> Option<Api> {
    let mut lines = source.lines().filter(|line| !line.trim().is_empty());
    let header: Vec<&str> = lines.next()?.split('|').collect();
    if header.first() != Some(&"@") || header.len() < 9 {
        return None;
    }
    Some(Api {
        slug: header[1].to_string(),
        portal_id: header[2].to_string(),
        name: header[3].to_string(),
        version: Some(header[4].to_string()).filter(|version| !version.is_empty()),
        path: header[5].trim_matches('/').to_string(),
        kind: if header[6] == "graphql" {
            ApiKind::GraphQl
        } else {
            ApiKind::Http
        },
        key_header: header[7].to_string(),
        subscription_required: header[8] == "sub",
        listed,
        description: header.get(9..).unwrap_or_default().join("|"),
        operations: lines.filter_map(parse_operation).collect(),
    })
}

fn parse_operation(line: &str) -> Option<Operation> {
    let fields: Vec<&str> = line.split('|').collect();
    let field = |index: usize| fields.get(index).copied().unwrap_or("");
    if fields.len() < 3 {
        return None;
    }
    let (name, portal_id) = field(0).split_once('=').unwrap_or((field(0), field(0)));
    let title = if field(7).is_empty() {
        name.replace('-', " ")
    } else {
        field(7).to_string()
    };
    // The portal marks few template parameters as required, but the gateway routes a request
    // only when every one of them is present, in the path or in the template's query string:
    // without it the call fails with 404 "Resource not found".
    let mut template_params = parse_params(field(3));
    for param in &mut template_params {
        param.required = true;
    }
    let mut query_params = parse_params(field(4));
    let mut header_params = parse_params(field(5));
    make_flags_distinct([
        ("path", &mut template_params),
        ("query", &mut query_params),
        ("header", &mut header_params),
    ]);
    Some(Operation {
        name: name.to_string(),
        portal_id: portal_id.to_string(),
        slug: kebab(name),
        method: field(1).to_string(),
        url_template: field(2).to_string(),
        template_params,
        query_params,
        header_params,
        body: expand_body_code(field(6)),
        title,
        sample_body: None,
    })
}

/// A parameter whose flag would repeat another parameter's, or one of the flags every operation
/// command shares, gets its kind as a prefix: the path parameter `account` becomes
/// `--path-account` because `--account` selects the CLI account.
fn make_flags_distinct(groups: [(&str, &mut Vec<Param>); 3]) {
    let mut taken: Vec<String> = RESERVED_FLAGS
        .iter()
        .map(|flag| (*flag).to_string())
        .collect();
    for (prefix, params) in groups {
        for param in params.iter_mut() {
            if taken.contains(&param.flag) {
                param.flag = format!("{prefix}-{}", param.flag);
            }
            taken.push(param.flag.clone());
        }
    }
}

fn parse_params(list: &str) -> Vec<Param> {
    list.split(',')
        .filter(|entry| !entry.is_empty())
        .map(|entry| {
            let (name_part, value_type) = entry.split_once(':').unwrap_or((entry, "string"));
            let required = name_part.ends_with('*');
            let name = name_part.trim_end_matches('*');
            Param {
                name: name.to_string(),
                flag: kebab(name),
                required,
                value_type: value_type.to_string(),
            }
        })
        .collect()
}

/// The catalog abbreviates the content-type lists that recur across hundreds of operations.
fn expand_body_code(code: &str) -> Vec<String> {
    let expanded = match code {
        "" => return Vec::new(),
        "j" => "application/json",
        "J" => "application/json,text/json,application/*+json",
        "P" => "application/json-patch+json,application/json,text/json,application/*+json",
        "X" => {
            "application/json,text/json,application/xml,text/xml,application/x-www-form-urlencoded"
        }
        literal => literal,
    };
    expanded.split(',').map(str::to_string).collect()
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;

    /// Operation counts per API as listed on the developer portal when the catalog was exported.
    /// A parse failure silently drops a line, so this pins every file's count.
    const EXPECTED_COUNTS: [(&str, usize); 32] = [
        ("audit-engagement-v1", 0),
        ("audit-engagement-v2", 0),
        ("auth-login", 3),
        ("auth-session", 3),
        ("client", 42),
        ("client-associate", 1),
        ("client-contact", 9),
        ("client-note", 5),
        ("firm", 64),
        ("data-scan", 4),
        ("document", 42),
        ("event-subscription", 6),
        ("event-notification", 11),
        ("iq", 11),
        ("notification", 3),
        ("data-access", 147),
        ("billing", 2),
        ("mailing-list", 11),
        ("email-invoice", 2),
        ("service-code", 11),
        ("time-capture", 20),
        ("time-capture-v2", 5),
        ("staff", 27),
        ("efile-status", 8),
        ("tax-v1", 17),
        ("tax", 38),
        ("tax-search", 2),
        ("scan-optimizer-signalr", 4),
        ("workflow-firm", 19),
        ("workflow-scheduler", 5),
        ("workflow-task", 57),
        ("workstream", 6),
    ];

    /// The same pin for the APIs the portal serves without listing them.
    const EXPECTED_UNLISTED_COUNTS: [(&str, usize); 32] = [
        ("bbt-pcs-tool", 44),
        ("bbt-return-dashboard", 11),
        ("bbt-return-manager", 83),
        ("bbt-tax-prep", 31),
        ("iq-event-manager", 87),
        ("iq-internal", 17),
        ("licensing", 8),
        ("nextgen-data-access", 3),
        ("permissions", 66),
        ("platform-demo", 5),
        ("platform-demo-secondary", 5),
        ("practice-internal", 2),
        ("practice-invoicing", 2),
        ("time-capture-transactions", 27),
        ("practice-workflow", 30),
        ("privileges", 4),
        ("profile", 0),
        ("publisher", 14),
        ("quickstart", 67),
        ("realm", 20),
        ("staff-graphql", 1),
        ("tax-forms-usage", 1),
        ("tax-k1", 35),
        ("tax-prep", 84),
        ("virus-scan", 5),
        ("scan-optimizer", 63),
        ("scan-optimizer-v2", 3),
        ("scan-optimizer-signalr-hub", 3),
        ("scan-optimizer-signalr-negotiate", 2),
        ("wksupport", 3),
        ("workflow-integration", 5),
        ("workflow-migration", 47),
    ];

    #[test]
    fn catalog_holds_every_published_api_and_operation() {
        let catalog = catalog();
        let counts = |listed: bool| -> Vec<(&str, usize)> {
            catalog
                .apis
                .iter()
                .filter(|api| api.listed == listed)
                .map(|api| (api.slug.as_str(), api.operations.len()))
                .collect()
        };
        assert_eq!(counts(true), EXPECTED_COUNTS);
        assert_eq!(counts(false), EXPECTED_UNLISTED_COUNTS);
        assert_eq!(catalog.operation_count(), 585 + 778);
    }

    #[test]
    fn api_slugs_are_unique_across_listed_and_unlisted() {
        let mut seen = BTreeSet::new();
        for api in &catalog().apis {
            assert!(
                seen.insert(normalize(&api.slug)),
                "duplicate API {}",
                api.slug
            );
        }
        assert_eq!(seen.len(), 64);
    }

    #[test]
    fn every_sample_is_valid_json_attached_to_a_real_operation() {
        let catalog = catalog();
        let mut attached = 0;
        for (api_slug, operation_name, sample) in sample_lines() {
            let api = catalog
                .find_api(api_slug)
                .unwrap_or_else(|| panic!("sample for unknown API {api_slug}"));
            let operation = api
                .operations
                .iter()
                .find(|operation| operation.name == operation_name)
                .unwrap_or_else(|| {
                    panic!("sample for unknown operation {api_slug} {operation_name}")
                });
            assert!(
                operation.has_body(),
                "{api_slug} {operation_name} takes no body"
            );
            assert_eq!(operation.sample_body, Some(sample));
            serde_json::from_str::<serde_json::Value>(sample)
                .unwrap_or_else(|error| panic!("{api_slug} {operation_name}: {error}"));
            attached += 1;
        }
        assert_eq!(attached, SAMPLES.lines().count());
        assert_eq!(attached, 271);
    }

    #[test]
    fn operation_slugs_are_unique_within_each_api() {
        for api in &catalog().apis {
            let mut seen = BTreeSet::new();
            for operation in &api.operations {
                assert!(
                    seen.insert(normalize(&operation.name)),
                    "{}: duplicate operation {}",
                    api.slug,
                    operation.slug
                );
                assert_ne!(operation.slug, "");
            }
        }
    }

    #[test]
    fn every_template_placeholder_has_a_declared_parameter() {
        for api in &catalog().apis {
            for operation in &api.operations {
                let declared: BTreeSet<&str> = operation
                    .template_params
                    .iter()
                    .map(|param| param.name.as_str())
                    .collect();
                let mut placeholders = BTreeSet::new();
                let mut rest = operation.url_template.as_str();
                while let Some((_, after_open)) = rest.split_once('{') {
                    let (name, after_close) = after_open.split_once('}').unwrap();
                    placeholders.insert(name);
                    rest = after_close;
                }
                assert_eq!(
                    placeholders, declared,
                    "{} {}: template placeholders and parameters differ",
                    api.slug, operation.slug
                );
            }
        }
    }

    #[test]
    fn parameter_flags_never_collide_with_each_other_or_the_shared_flags() {
        for api in &catalog().apis {
            for operation in &api.operations {
                let mut seen: BTreeSet<&str> = RESERVED_FLAGS.into_iter().collect();
                for param in operation.params() {
                    assert!(
                        seen.insert(param.flag.as_str()),
                        "{} {}: flag --{} is ambiguous",
                        api.slug,
                        operation.slug,
                        param.flag
                    );
                }
            }
        }
    }

    #[test]
    fn methods_and_templates_are_well_formed() {
        const METHODS: [&str; 7] = ["GET", "POST", "PUT", "PATCH", "DELETE", "OPTIONS", "HEAD"];
        for api in &catalog().apis {
            assert_ne!(api.path, "");
            assert_ne!(api.name, "");
            assert!(
                ["IntegratorKey", "Ocp-Apim-Subscription-Key"].contains(&api.key_header.as_str())
            );
            for operation in &api.operations {
                assert!(METHODS.contains(&operation.method.as_str()));
                assert!(operation.url_template.starts_with('/'));
            }
        }
    }

    #[test]
    fn kebab_splits_camel_case_acronyms_and_punctuation() {
        assert_eq!(kebab("GetV21Task"), "get-v21-task");
        assert_eq!(kebab("ARChargesRequest-v1"), "ar-charges-request-v1");
        assert_eq!(
            kebab("Creates-CPECourseCredit"),
            "creates-cpe-course-credit"
        );
        assert_eq!(
            kebab("Authenticates-the-user---Azure"),
            "authenticates-the-user-azure"
        );
        assert_eq!(kebab("$filter"), "filter");
        assert_eq!(kebab("CLIENTGUID"), "clientguid");
        assert_eq!(kebab("clientContactGuid"), "client-contact-guid");
    }

    #[test]
    fn operations_are_found_by_slug_portal_name_or_portal_id() {
        let catalog = catalog();
        let task = catalog.find_api("workflow-task").unwrap();
        for spelling in ["get-v21-task", "GetV21Task", "getv21task"] {
            assert_eq!(task.find_operation(spelling).unwrap().name, "GetV21Task");
        }
        let data_access = catalog.find_api("data-access").unwrap();
        assert_eq!(
            data_access
                .find_operation("617d47d0c683e517f4976ffc")
                .unwrap()
                .slug,
            "address-request-v1"
        );
    }

    #[test]
    fn unknown_operation_suggests_close_matches() {
        let client = catalog().find_api("client").unwrap();
        let Err(CliError::Usage(message)) = client.require_operation("favorite") else {
            panic!("expected a usage error");
        };
        assert!(message.contains("gets-a-list-of-favorite-clients"));
    }

    fn values(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
        pairs
            .iter()
            .map(|(name, value)| ((*name).to_string(), (*value).to_string()))
            .collect()
    }

    #[test]
    fn build_url_substitutes_path_parameters_and_encodes_them() {
        let api = catalog().find_api("client").unwrap();
        let operation = api
            .find_operation("gets-the-list-of-responsible-staff")
            .unwrap();
        let url = operation
            .build_url(
                api,
                "https://api.cchaxcess.com",
                &values(&[("clientguid", "a b/c")]),
                &[],
            )
            .unwrap();
        assert_eq!(
            url,
            "https://api.cchaxcess.com/api/ClientService/v1.0/Client/a%20b%2Fc/ResponsibleStaffs"
        );
    }

    #[test]
    fn build_url_fills_template_query_parameters_and_appends_declared_ones() {
        let api = catalog().find_api("client").unwrap();
        let operation = api
            .find_operation("get-client-based-on-the-client-id-and-client-sub-id")
            .unwrap();
        let url = operation
            .build_url(
                api,
                "https://api.cchaxcess.com",
                &values(&[("id", "ACME 1"), ("subid", "02")]),
                &[("extra".into(), "1".into())],
            )
            .unwrap();
        assert_eq!(
            url,
            "https://api.cchaxcess.com/api/ClientService/v1.0/Client?id=ACME+1&subid=02&extra=1"
        );
    }

    #[test]
    fn build_url_keeps_fixed_query_parts_of_the_template() {
        let api = catalog().find_api("document").unwrap();
        let operation = api
            .find_operation("search-document-based-search-text-and-get-the-list-of-search-results")
            .unwrap();
        let url = operation
            .build_url(
                api,
                "https://api.cchaxcess.com",
                &values(&[("search-text", "w2")]),
                &[],
            )
            .unwrap();
        assert_eq!(
            url,
            "https://api.cchaxcess.com/api/DocumentService/v1.0/Document?action=Search&searchText=w2"
        );
    }

    #[test]
    fn build_url_reports_a_missing_required_parameter_by_flag() {
        let api = catalog().find_api("client-contact").unwrap();
        let operation = api.find_operation("get-linked-clients").unwrap();
        let Err(CliError::Usage(message)) =
            operation.build_url(api, "https://api.cchaxcess.com", &BTreeMap::new(), &[])
        else {
            panic!("expected a usage error");
        };
        assert!(message.contains("--client-contact-guid"));
    }

    #[test]
    fn template_parameters_in_the_query_string_are_required_too() {
        // The portal leaves INCLUDENOSELECTION unmarked, but the gateway answers 404 without it.
        let api = catalog().find_api("time-capture").unwrap();
        let operation = api.find_operation("get-work-location-lookup").unwrap();
        assert!(operation.template_params[0].required);
        let Err(CliError::Usage(message)) =
            operation.build_url(api, "https://api.cchaxcess.com", &BTreeMap::new(), &[])
        else {
            panic!("expected a usage error");
        };
        assert!(message.contains("--includenoselection"));
        let url = operation
            .build_url(
                api,
                "https://api.cchaxcess.com",
                &values(&[("includenoselection", "true")]),
                &[],
            )
            .unwrap();
        assert!(url.ends_with("/TimeCapture/GetWorkLocationLookup?includeNoSel=true"));
    }

    #[test]
    fn a_parameter_named_like_a_shared_flag_gets_a_prefixed_flag() {
        let api = catalog().find_api("realm").unwrap();
        let operation = api.find_operation("delete-user-id-account").unwrap();
        let flags: Vec<&str> = operation
            .params()
            .map(|param| param.flag.as_str())
            .collect();
        assert_eq!(flags, ["id", "path-account", "token", "x-correlation-id"]);
        let url = operation
            .build_url(
                api,
                "https://api.cchaxcess.com",
                &values(&[("id", "u1"), ("path-account", "a1")]),
                &[],
            )
            .unwrap();
        assert_eq!(url, "https://api.cchaxcess.com/RealmService/User/u1/a1");
    }

    #[test]
    fn declared_header_parameters_become_request_headers() {
        let api = catalog().find_api("workflow-integration").unwrap();
        let operation = api.find_operation("get-v1-firm-tasktype").unwrap();
        assert!(matches!(
            operation.header_values(&BTreeMap::new()),
            Err(CliError::Usage(message)) if message.contains("--x-tenant-id")
        ));
        assert_eq!(
            operation
                .header_values(&values(&[("x-tenant-id", "tenant-1")]))
                .unwrap(),
            vec![("X-Tenant-Id".to_string(), "tenant-1".to_string())]
        );
    }

    #[test]
    fn template_query_placeholders_are_filled_for_multi_parameter_templates() {
        let api = catalog().find_api("tax-k1").unwrap();
        let operation = api.find_operation("get-api-k1-mapping").unwrap();
        let url = operation
            .build_url(
                api,
                "https://api.cchaxcess.com",
                &values(&[
                    ("source-tax-system", "A"),
                    ("target-tax-system", "B"),
                    ("tax-year", "2025"),
                ]),
                &[],
            )
            .unwrap();
        assert_eq!(
            url,
            "https://api.cchaxcess.com/k1ix/api/K1Mapping?sourceTaxSystem=A&targetTaxSystem=B&taxYear=2025"
        );
    }

    #[test]
    fn unlisted_apis_are_marked_and_answer_to_portal_operation_ids() {
        let api = catalog().find_api("time-capture-transactions").unwrap();
        assert!(!api.listed);
        assert!(catalog().find_api("time-capture").unwrap().listed);
        let k1 = catalog().find_api("tax-k1").unwrap();
        assert_eq!(
            k1.find_operation("get-api-k1mapping-filter-taxyear-taxyear")
                .unwrap()
                .slug,
            "get-api-k1-mapping-filter"
        );
    }

    #[test]
    fn versioned_graphql_api_puts_the_version_in_the_path() {
        let api = catalog().find_api("audit-engagement-v2").unwrap();
        assert_eq!(api.kind, ApiKind::GraphQl);
        assert_eq!(
            api.base_url("https://api.cchaxcess.com"),
            "https://api.cchaxcess.com/audit/engagement/v2"
        );
    }

    #[test]
    fn portal_urls_deep_link_to_the_operation() {
        let api = catalog().find_api("staff").unwrap();
        let operation = api.find_operation("search-for-staff").unwrap();
        assert_eq!(
            operation.portal_url(api),
            "https://developers.cchaxcess.com/api-details#api=5afbd90c82a54afe9599d1b470114459&operation=Search-for-Staff"
        );
    }
}
