use std::collections::BTreeMap;
use std::io::IsTerminal;
use std::path::PathBuf;

use clap::{Arg, ArgAction, ArgMatches, CommandFactory, FromArgMatches, Parser, Subcommand};
use serde_json::Value;

use crate::account::{self as domain, DEFAULT_SCOPES};
use crate::auth::authcode::{self, DEFAULT_PORT};
use crate::catalog::{Api, ApiKind, Operation, Param, catalog};
use crate::commands::call::CallArgs;
use crate::commands::{
    self, BodyArgs, account, api as api_commands, call, config_cmd, graphql, raw, skill, update,
};
use crate::context::context_for;
use crate::error::CliError;
use crate::output;
use crate::secrets::KeyringStore;

#[derive(Parser)]
#[command(
    name = "cch-practice-cli",
    version,
    about = "CCH Axcess Practice API CLI for AI agents",
    long_about = "CCH Axcess Practice API CLI for AI agents.\n\nEvery API published at https://developers.cchaxcess.com/apis is a subcommand, and every one of its operations is a subcommand of that:\n\n  cch-practice-cli <api> <operation> [--<parameter> <value>]... [--data '<json>']\n\nDiscover them with `cch-practice-cli api list`, `api ops <api>`, `api search <text>` and `api describe <api> <operation>`. Output is JSON on stdout; errors are JSON on stderr with exit code 1 (API), 2 (usage), 3 (auth) or 4 (network).",
    propagate_version = true,
    color = clap::ColorChoice::Never
)]
pub struct Cli {
    /// Account alias (falls back to $CCH_PRACTICE_ACCOUNT, then the configured default)
    #[arg(long, global = true)]
    pub account: Option<String>,
    /// Pretty-print JSON output
    #[arg(long, global = true)]
    pub pretty: bool,
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand)]
pub enum Command {
    /// Manage stored account credentials and aliases
    Account {
        #[command(subcommand)]
        action: AccountAction,
    },
    /// Discover the APIs and operations this CLI can call (no network, no account needed)
    Api {
        #[command(subcommand)]
        action: ApiAction,
    },
    /// Send an arbitrary request to any path on the CCH Axcess API gateway
    #[command(
        after_help = "Examples:\n  cch-practice-cli raw GET /api/FirmService/v1.0/Firm/FirmOffices\n  cch-practice-cli raw POST /api/PracticeService/v1.0/Practice/OpenInvoices --data '{\"ClientGuid\":\"<guid>\",\"PageIndex\":1,\"PageSize\":50}'"
    )]
    Raw {
        #[arg(value_enum, ignore_case = true)]
        method: HttpMethodArg,
        /// Path on the gateway (e.g. /api/StaffService/v1.0/staff/profile) or an absolute URL
        path: String,
        /// Repeatable key=value query parameter
        #[arg(long = "query")]
        query: Vec<String>,
        /// Repeatable 'Name: value' header
        #[arg(long = "header")]
        header: Vec<String>,
        /// JSON request body: inline, @file, or - for stdin
        #[arg(long)]
        data: Option<String>,
        /// Repeatable multipart field: name=value or name=@file
        #[arg(long = "form")]
        form: Vec<String>,
        /// File sent verbatim as the request body
        #[arg(long = "body-file")]
        body_file: Option<PathBuf>,
        /// Content type of --body-file (default application/octet-stream)
        #[arg(long = "content-type")]
        content_type: Option<String>,
        /// Write the response body to this file instead of stdout
        #[arg(long)]
        output: Option<PathBuf>,
    },
    /// Get or set persisted CLI configuration
    Config {
        #[command(subcommand)]
        action: ConfigAction,
    },
    /// Install or refresh the bundled agent skill (SKILL.md) into your Claude skills dir
    #[command(after_help = "Examples:\n  cch-practice-cli skill install\n  \
cch-practice-cli skill install --dir ~/.config/claude/skills/cch-practice-cli")]
    Skill {
        #[command(subcommand)]
        action: SkillAction,
    },
    /// Check for or install the latest release from GitHub
    #[command(
        after_help = "Examples:\n  cch-practice-cli update --check\n  cch-practice-cli update"
    )]
    Update {
        /// Only report whether a newer release is available; do not install it
        #[arg(long)]
        check: bool,
        /// Do not refresh the bundled agent skill after updating the binary
        #[arg(long = "no-skill")]
        no_skill: bool,
    },
}

#[derive(Subcommand)]
pub enum AccountAction {
    /// Add or overwrite an account alias by logging in; the first account added becomes the default
    #[command(
        after_help = "Examples:\n  cch-practice-cli account add prod --client-id CLIENT_ID\n  cch-practice-cli account add prod --client-id CLIENT_ID --redirect-uri 'https://example.com/oauth/callback?app=1'\n  cch-practice-cli account add prod --client-id CLIENT_ID --redirect-uri https://localhost:8765/callback\n\nThe client id and client secret come from the client application registered in CCH Axcess; the integrator key is your developer-portal subscription key. Secrets are never flags: set CCH_PRACTICE_CLI_CLIENT_SECRET and CCH_PRACTICE_CLI_INTEGRATOR_KEY, or run interactively to be prompted.\n\nThe redirect URI must be registered on that client application. Without --redirect-uri it is http://localhost:<port>/callback. A --redirect-uri on this machine (localhost, 127.0.0.1 or redirect.localtest.me) is served by the CLI itself. Any other --redirect-uri is treated as a relay page: the CLI sends it to CCH but listens on http://localhost:<port>/callback, where the relay page must forward the browser with the same query string. Every login's state starts with cli- so a relay page can recognize it. --paste skips listening and reads the final URL from stdin."
    )]
    Add {
        alias: String,
        /// Client id of the OAuth client application registered in CCH Axcess
        #[arg(long = "client-id")]
        client_id: String,
        /// Redirect URI exactly as registered on that client application (default: the localhost callback on --port)
        #[arg(long = "redirect-uri")]
        redirect_uri: Option<String>,
        /// Local port for the default redirect URI, and for the listener a relay page forwards to
        #[arg(long, default_value_t = DEFAULT_PORT)]
        port: u16,
        /// Space-separated OAuth scopes to request
        #[arg(long, default_value = DEFAULT_SCOPES)]
        scope: String,
        /// Paste the redirected URL instead of listening for it on a local port
        #[arg(long)]
        paste: bool,
    },
    /// List configured account aliases (never prints secrets)
    List,
    /// Change which alias is used when neither --account nor $CCH_PRACTICE_ACCOUNT is given
    #[command(after_help = "Example: cch-practice-cli account set-default prod")]
    SetDefault { alias: String },
    /// Remove an account alias and its stored secrets
    #[command(after_help = "Example: cch-practice-cli account remove prod")]
    Remove { alias: String },
    /// Verify stored credentials by fetching the logged-in user's staff profile
    #[command(
        after_help = "Examples:\n  cch-practice-cli account test\n  cch-practice-cli account test --account prod"
    )]
    Test,
}

#[derive(Subcommand)]
pub enum ApiAction {
    /// List every API with its operation count
    List,
    /// List one API's operations
    #[command(
        after_help = "Examples:\n  cch-practice-cli api ops client\n  cch-practice-cli api ops firm --search office"
    )]
    Ops {
        api: String,
        /// Only operations whose name, title or path contains this text
        #[arg(long)]
        search: Option<String>,
    },
    /// Show one operation's request line, parameters, body types and documentation link
    #[command(after_help = "Example: cch-practice-cli api describe staff search-for-staff")]
    Describe { api: String, operation: String },
    /// Find operations across every API by name, title or path
    #[command(after_help = "Example: cch-practice-cli api search invoice")]
    Search { text: String },
}

#[derive(Subcommand)]
pub enum ConfigAction {
    /// Print a config value, or the whole effective config when no key is given
    #[command(after_help = "Example: cch-practice-cli config get default_account")]
    Get { key: Option<String> },
    /// Persist a config value
    #[command(after_help = "Example: cch-practice-cli config set default_account prod")]
    Set { key: String, value: String },
}

#[derive(Subcommand)]
pub enum SkillAction {
    /// Write the embedded SKILL.md to your Claude skills dir (skips a symlinked/repo-tracked copy)
    Install {
        /// Target dir (default: $CLAUDE_CONFIG_DIR or ~/.claude, under skills/cch-practice-cli)
        #[arg(long)]
        dir: Option<PathBuf>,
    },
}

#[derive(Clone, Copy, clap::ValueEnum)]
pub enum HttpMethodArg {
    Get,
    Post,
    Put,
    Patch,
    Delete,
    Options,
    Head,
}

impl HttpMethodArg {
    fn to_method(self) -> reqwest::Method {
        match self {
            HttpMethodArg::Get => reqwest::Method::GET,
            HttpMethodArg::Post => reqwest::Method::POST,
            HttpMethodArg::Put => reqwest::Method::PUT,
            HttpMethodArg::Patch => reqwest::Method::PATCH,
            HttpMethodArg::Delete => reqwest::Method::DELETE,
            HttpMethodArg::Options => reqwest::Method::OPTIONS,
            HttpMethodArg::Head => reqwest::Method::HEAD,
        }
    }
}

/// Parses the command line, runs the command, prints its JSON result or error, and returns the
/// process exit code.
pub async fn cli_main() -> u8 {
    let matches = match full_command().try_get_matches() {
        Ok(matches) => matches,
        Err(clap_error) => return handle_clap_error(&clap_error),
    };
    let pretty = matches.get_flag("pretty");
    match dispatch(&matches).await {
        Ok(result) => {
            output::print_json(&result, pretty);
            0
        }
        Err(error) => {
            output::print_error(&error);
            error.exit_code()
        }
    }
}

/// The derived fixed commands plus one generated subcommand per catalogued API, each with one
/// generated subcommand per operation.
#[must_use]
pub fn full_command() -> clap::Command {
    catalog().apis.iter().fold(Cli::command(), |command, api| {
        command.subcommand(api_command(api))
    })
}

/// clap's own help/version/error rendering is human-readable text, not the stdout-JSON /
/// stderr-JSON contract. `--help`/`--version` are a documented exception (human text on stdout,
/// exit 0); every other parse failure is folded into the same `CliError::Usage` envelope every
/// other invocation error goes through, so an agent never has to special-case clap's output.
fn handle_clap_error(clap_error: &clap::Error) -> u8 {
    use clap::error::ErrorKind;
    match clap_error.kind() {
        ErrorKind::DisplayHelp | ErrorKind::DisplayVersion => {
            print!("{clap_error}");
            0
        }
        _ => {
            let usage_error = CliError::Usage(clap_error.render().to_string().trim().to_string());
            output::print_error(&usage_error);
            usage_error.exit_code()
        }
    }
}

async fn dispatch(matches: &ArgMatches) -> Result<Value, CliError> {
    if let Some((name, api_matches)) = matches.subcommand()
        && let Some(api) = catalog().apis.iter().find(|api| api.slug == name)
    {
        let account_flag = matches.get_one::<String>("account").map(String::as_str);
        return dispatch_api(api, api_matches, account_flag).await;
    }
    let cli = Cli::from_arg_matches(matches)
        .map_err(|clap_error| CliError::Usage(clap_error.render().to_string()))?;
    dispatch_fixed(&cli).await
}

async fn dispatch_fixed(cli: &Cli) -> Result<Value, CliError> {
    match &cli.command {
        Command::Account { action } => dispatch_account(cli, action).await,
        Command::Api { action } => dispatch_api_discovery(action),
        Command::Raw {
            method,
            path,
            query,
            header,
            data,
            form,
            body_file,
            content_type,
            output,
        } => {
            let query_pairs = commands::parse_key_value_pairs(query, "--query")?;
            let header_pairs = commands::parse_header_pairs(header)?;
            let body = BodyArgs {
                data: data.clone(),
                form: form.clone(),
                body_file: body_file.clone(),
                content_type: content_type.clone(),
            }
            .into_request_body()?;
            let context = context_for(cli.account.as_deref())?;
            raw::call(
                &context.client,
                method.to_method(),
                path,
                &query_pairs,
                &header_pairs,
                body,
                output.as_deref(),
            )
            .await
        }
        Command::Config { action } => {
            let config_path = crate::config::default_config_path()?;
            match action {
                ConfigAction::Get { key } => config_cmd::get(&config_path, key.as_deref()),
                ConfigAction::Set { key, value } => config_cmd::set(&config_path, key, value),
            }
        }
        Command::Skill { action } => match action {
            SkillAction::Install { dir } => skill::install(dir.as_deref()),
        },
        Command::Update { check, no_skill } => update::run(*check, *no_skill).await,
    }
}

async fn dispatch_account(cli: &Cli, action: &AccountAction) -> Result<Value, CliError> {
    let config_path = crate::config::default_config_path()?;
    match action {
        AccountAction::Add {
            alias,
            client_id,
            redirect_uri,
            port,
            scope,
            paste,
        } => {
            // Checked before prompting for secrets, so a bad value fails fast.
            let redirect_uri = match redirect_uri {
                Some(given) => authcode::validate_redirect_uri(given)?,
                None => authcode::default_redirect_uri(*port),
            };
            let args = account::AddArgs {
                alias: alias.clone(),
                client_id: client_id.clone(),
                client_secret: resolve_secret("CCH_PRACTICE_CLI_CLIENT_SECRET", "Client secret")?,
                integrator_key: resolve_secret(
                    "CCH_PRACTICE_CLI_INTEGRATOR_KEY",
                    "Integrator key",
                )?,
                redirect_uri,
                scopes: scope.clone(),
                relay_port: *port,
                paste: *paste,
            };
            account::add(&config_path, &KeyringStore, &reqwest::Client::new(), &args).await
        }
        AccountAction::List => account::list(&config_path),
        AccountAction::SetDefault { alias } => account::set_default(&config_path, alias),
        AccountAction::Remove { alias } => account::remove(&config_path, &KeyringStore, alias),
        AccountAction::Test => {
            let context = context_for(cli.account.as_deref())?;
            account::test(&context.alias, &context.client).await
        }
    }
}

fn dispatch_api_discovery(action: &ApiAction) -> Result<Value, CliError> {
    match action {
        ApiAction::List => Ok(api_commands::list(catalog())),
        ApiAction::Ops { api, search } => api_commands::ops(catalog(), api, search.as_deref()),
        ApiAction::Describe { api, operation } => {
            api_commands::describe(catalog(), &domain::api_base(), api, operation)
        }
        ApiAction::Search { text } => Ok(api_commands::search(catalog(), text)),
    }
}

async fn dispatch_api(
    api: &Api,
    api_matches: &ArgMatches,
    account_flag: Option<&str>,
) -> Result<Value, CliError> {
    let Some((operation_name, operation_matches)) = api_matches.subcommand() else {
        return Err(CliError::Usage(format!(
            "missing operation; run `cch-practice-cli api ops {}`",
            api.slug
        )));
    };
    if api.kind == ApiKind::GraphQl {
        let document = commands::read_text_arg(&required_text(operation_matches, GRAPHQL_QUERY)?)?;
        let variables = operation_matches
            .get_one::<String>(GRAPHQL_VARIABLES)
            .map(|raw_variables| commands::read_data_arg(raw_variables))
            .transpose()?;
        let operation_label = operation_matches.get_one::<String>(GRAPHQL_OPERATION_NAME);
        let context = context_for(account_flag)?;
        return graphql::query(
            &context.client,
            api,
            &document,
            variables,
            operation_label.map(String::as_str),
        )
        .await;
    }

    let operation = api.require_operation(operation_name)?;
    let args = call_args(operation, operation_matches)?;
    let context = context_for(account_flag)?;
    call::call(&context.client, api, operation, args).await
}

fn call_args(operation: &Operation, matches: &ArgMatches) -> Result<CallArgs, CliError> {
    let values: BTreeMap<String, String> = operation
        .params()
        .filter_map(|param| {
            matches
                .get_one::<String>(param.flag.as_str())
                .map(|value| (param.flag.clone(), value.clone()))
        })
        .collect();
    let body = BodyArgs {
        data: matches.get_one::<String>(SHARED_DATA).cloned(),
        form: repeated(matches, SHARED_FORM),
        body_file: matches.get_one::<PathBuf>(SHARED_BODY_FILE).cloned(),
        content_type: matches.get_one::<String>(SHARED_CONTENT_TYPE).cloned(),
    }
    .into_request_body()?;
    Ok(CallArgs {
        values,
        extra_query: commands::parse_key_value_pairs(&repeated(matches, SHARED_QUERY), "--query")?,
        headers: commands::parse_header_pairs(&repeated(matches, SHARED_HEADER))?,
        body,
        output: matches.get_one::<PathBuf>(SHARED_OUTPUT).cloned(),
    })
}

fn repeated(matches: &ArgMatches, id: &str) -> Vec<String> {
    matches
        .get_many::<String>(id)
        .into_iter()
        .flatten()
        .cloned()
        .collect()
}

fn required_text(matches: &ArgMatches, id: &str) -> Result<String, CliError> {
    matches
        .get_one::<String>(id)
        .cloned()
        .ok_or_else(|| CliError::Usage(format!("missing required argument --{id}")))
}

/// Never a flag (it would leak into shell history): the env var for scripted use, else a hidden
/// interactive prompt.
fn resolve_secret(env_variable: &str, label: &str) -> Result<String, CliError> {
    if let Ok(secret) = std::env::var(env_variable)
        && !secret.is_empty()
    {
        return Ok(secret);
    }
    if std::io::stdin().is_terminal() {
        return rpassword::prompt_password(format!("{label}: ")).map_err(|read_error| {
            CliError::Usage(format!(
                "failed to read {}: {read_error}",
                label.to_lowercase()
            ))
        });
    }
    Err(CliError::Usage(format!(
        "set {env_variable} or run interactively to be prompted for the {}",
        label.to_lowercase()
    )))
}

// Ids of the arguments every generated operation command shares. The double underscore keeps
// them from ever colliding with an operation parameter's name, which is that argument's id.
const SHARED_QUERY: &str = "__query";
const SHARED_HEADER: &str = "__header";
const SHARED_DATA: &str = "__data";
const SHARED_FORM: &str = "__form";
const SHARED_BODY_FILE: &str = "__body_file";
const SHARED_CONTENT_TYPE: &str = "__content_type";
const SHARED_OUTPUT: &str = "__output";

const GRAPHQL_QUERY: &str = "query";
const GRAPHQL_VARIABLES: &str = "variables";
const GRAPHQL_OPERATION_NAME: &str = "operation-name";

const UNLISTED_NOTE: &str = "\n\nUnlisted: the developer portal serves this API but does not show it on its APIs page. It may be internal or need a separate entitlement, so calls can be refused.";

fn api_command(api: &'static Api) -> clap::Command {
    let size = match api.kind {
        ApiKind::GraphQl => "GraphQL".to_string(),
        ApiKind::Http => format!("{} operations", api.operations.len()),
    };
    let summary = if api.listed {
        format!("{} ({size})", display_name(api))
    } else {
        format!("{} ({size}, unlisted)", display_name(api))
    };
    let command = clap::Command::new(api.slug.as_str())
        .about(summary)
        .long_about(format!(
            "{}\n\n{}{}\n\nDocumentation: {}",
            display_name(api),
            api.description,
            if api.listed { "" } else { UNLISTED_NOTE },
            api.portal_url()
        ))
        .subcommand_required(true)
        .arg_required_else_help(true);
    if api.kind == ApiKind::GraphQl {
        return command.subcommand(graphql_command(api));
    }
    api.operations.iter().fold(command, |command, operation| {
        command.subcommand(operation_command(api, operation))
    })
}

fn display_name(api: &Api) -> String {
    match &api.version {
        Some(version) => format!("{} {version}", api.name),
        None => api.name.clone(),
    }
}

fn graphql_command(api: &'static Api) -> clap::Command {
    clap::Command::new("query")
        .about("Run a GraphQL query or mutation document")
        .after_help(format!(
            "Example: cch-practice-cli {} query --query '{{ __schema {{ queryType {{ name }} }} }}'",
            api.slug
        ))
        .arg(
            Arg::new(GRAPHQL_QUERY)
                .long(GRAPHQL_QUERY)
                .required(true)
                .help("GraphQL document: inline, @file, or - for stdin"),
        )
        .arg(
            Arg::new(GRAPHQL_VARIABLES)
                .long(GRAPHQL_VARIABLES)
                .help("Variables as JSON: inline, @file, or - for stdin"),
        )
        .arg(
            Arg::new(GRAPHQL_OPERATION_NAME)
                .long(GRAPHQL_OPERATION_NAME)
                .help("Operation to run when the document defines several"),
        )
}

fn operation_command(api: &'static Api, operation: &'static Operation) -> clap::Command {
    let details = format!(
        "{}\n\n{} /{}{}\nRequest and response schemas: {}",
        operation.title,
        operation.method,
        api.path,
        operation.url_template,
        operation.portal_url(api)
    );

    let command = clap::Command::new(operation.slug.as_str())
        .about(format!("{} — {}", operation.method, operation.title))
        .long_about(details);
    // The portal's own spellings (`GetV21Task`, or its operation id) work too, wherever they
    // differ from the slug.
    let mut spellings = vec![operation.name.as_str(), operation.portal_id.as_str()];
    spellings.dedup();
    let command = spellings
        .into_iter()
        .filter(|spelling| *spelling != operation.slug)
        .fold(command, clap::Command::alias);
    let command = operation
        .template_params
        .iter()
        .fold(command, |command, param| {
            let required = param.required || operation.is_path_param(param);
            command.arg(param_arg(param, required, "path"))
        });
    let command = operation
        .query_params
        .iter()
        .fold(command, |command, param| {
            command.arg(param_arg(param, param.required, "query"))
        });
    let command = operation
        .header_params
        .iter()
        .fold(command, |command, param| {
            command.arg(param_arg(param, param.required, "header"))
        });
    shared_args(command, operation)
}

/// The argument id is the flag, which the catalog guarantees is unique within the operation and
/// different from every shared flag.
fn param_arg(param: &'static Param, required: bool, kind: &str) -> Arg {
    Arg::new(param.flag.as_str())
        .long(param.flag.as_str())
        .value_name(param.name.as_str())
        .required(required)
        .help(format!(
            "{} ({kind} parameter, {})",
            param.name, param.value_type
        ))
}

fn shared_args(command: clap::Command, operation: &Operation) -> clap::Command {
    let data_help = if operation.has_body() {
        format!(
            "JSON request body: inline, @file, or - for stdin (accepts {})",
            operation.body.join(", ")
        )
    } else {
        "JSON request body: inline, @file, or - for stdin".to_string()
    };
    command
        .arg(
            Arg::new(SHARED_DATA)
                .long("data")
                .value_name("JSON")
                .help(data_help),
        )
        .arg(
            Arg::new(SHARED_FORM)
                .long("form")
                .value_name("NAME=VALUE")
                .action(ArgAction::Append)
                .help("Repeatable multipart field: name=value or name=@file"),
        )
        .arg(
            Arg::new(SHARED_BODY_FILE)
                .long("body-file")
                .value_name("FILE")
                .value_parser(clap::value_parser!(PathBuf))
                .help("File sent verbatim as the request body"),
        )
        .arg(
            Arg::new(SHARED_CONTENT_TYPE)
                .long("content-type")
                .value_name("TYPE")
                .help("Content type of --body-file (default application/octet-stream)"),
        )
        .arg(
            Arg::new(SHARED_QUERY)
                .long("query")
                .value_name("KEY=VALUE")
                .action(ArgAction::Append)
                .help("Repeatable extra query parameter"),
        )
        .arg(
            Arg::new(SHARED_HEADER)
                .long("header")
                .value_name("NAME: VALUE")
                .action(ArgAction::Append)
                .help("Repeatable extra request header"),
        )
        .arg(
            Arg::new(SHARED_OUTPUT)
                .long("output")
                .value_name("FILE")
                .value_parser(clap::value_parser!(PathBuf))
                .help("Write the response body to this file instead of stdout"),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generated_command_tree_is_internally_consistent() {
        // clap's debug assertions catch duplicate ids, flags and subcommand names across all
        // 585 generated operation commands.
        full_command().debug_assert();
    }

    #[test]
    fn every_api_and_operation_is_a_subcommand() {
        let command = full_command();
        for api in &catalog().apis {
            let api_subcommand = command
                .find_subcommand(api.slug.as_str())
                .unwrap_or_else(|| panic!("missing subcommand for API {}", api.slug));
            for operation in &api.operations {
                assert!(
                    api_subcommand
                        .find_subcommand(operation.slug.as_str())
                        .is_some(),
                    "missing subcommand {} {}",
                    api.slug,
                    operation.slug
                );
            }
        }
    }

    #[test]
    fn operation_parameters_parse_into_call_args() {
        let matches = full_command()
            .try_get_matches_from([
                "cch-practice-cli",
                "data-scan",
                "get-scans",
                "--tax-year",
                "2025",
                "--search-text",
                "k1",
                "--query",
                "extra=1",
                "--header",
                "Accept: application/json",
            ])
            .unwrap();
        let (_, api_matches) = matches.subcommand().unwrap();
        let (operation_name, operation_matches) = api_matches.subcommand().unwrap();
        let api = catalog().find_api("data-scan").unwrap();
        let operation = api.require_operation(operation_name).unwrap();
        let args = call_args(operation, operation_matches).unwrap();
        assert_eq!(args.values["tax-year"], "2025");
        assert_eq!(args.values["search-text"], "k1");
        assert_eq!(
            args.extra_query,
            vec![("extra".to_string(), "1".to_string())]
        );
        assert_eq!(args.headers[0].0, "Accept");
        assert!(args.body.is_none());
    }

    #[test]
    fn path_parameters_are_required_even_when_the_portal_does_not_mark_them() {
        // the portal leaves CLIENTGUID unmarked on this operation, but it is a path segment
        let result = full_command().try_get_matches_from([
            "cch-practice-cli",
            "client-note",
            "gets-the-client-note-details-based-on-the-client-guid",
        ]);
        assert!(result.is_err());
    }

    #[test]
    fn operations_also_answer_to_their_portal_names() {
        let matches = full_command()
            .try_get_matches_from([
                "cch-practice-cli",
                "workflow-task",
                "GetV21Task",
                "--task-id",
                "7",
            ])
            .unwrap();
        let (_, api_matches) = matches.subcommand().unwrap();
        assert_eq!(api_matches.subcommand_name(), Some("get-v21-task"));
    }

    #[test]
    fn header_and_colliding_parameters_parse_under_their_distinct_flags() {
        let matches = full_command()
            .try_get_matches_from([
                "cch-practice-cli",
                "realm",
                "delete-user-id-account",
                "--id",
                "u1",
                "--path-account",
                "a1",
                "--x-correlation-id",
                "c-9",
                "--account",
                "prod",
            ])
            .unwrap();
        assert_eq!(
            matches.get_one::<String>("account").map(String::as_str),
            Some("prod")
        );
        let (_, api_matches) = matches.subcommand().unwrap();
        let (operation_name, operation_matches) = api_matches.subcommand().unwrap();
        let api = catalog().find_api("realm").unwrap();
        let operation = api.require_operation(operation_name).unwrap();
        let args = call_args(operation, operation_matches).unwrap();
        assert_eq!(args.values["path-account"], "a1");
        assert_eq!(
            operation.header_values(&args.values).unwrap(),
            vec![("X-Correlation-ID".to_string(), "c-9".to_string())]
        );
    }

    #[test]
    fn global_flags_work_after_a_generated_operation() {
        let matches = full_command()
            .try_get_matches_from([
                "cch-practice-cli",
                "firm",
                "get-all-firm-offices-within-the-firm",
                "--account",
                "sandbox",
                "--pretty",
            ])
            .unwrap();
        assert_eq!(
            matches.get_one::<String>("account").map(String::as_str),
            Some("sandbox")
        );
        assert!(matches.get_flag("pretty"));
    }

    #[test]
    fn fixed_commands_still_parse_through_the_derived_struct() {
        let matches = full_command()
            .try_get_matches_from([
                "cch-practice-cli",
                "api",
                "ops",
                "client",
                "--search",
                "phone",
            ])
            .unwrap();
        let cli = Cli::from_arg_matches(&matches).unwrap();
        assert!(matches!(
            cli.command,
            Command::Api {
                action: ApiAction::Ops { .. }
            }
        ));
    }
}
