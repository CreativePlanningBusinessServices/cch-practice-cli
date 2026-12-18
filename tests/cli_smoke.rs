use assert_cmd::Command;
use predicates::prelude::*;
use serde_json::Value;

fn cli() -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_cch-practice-cli"));
    // Point the CLI at a config that does not exist so a developer's real accounts never leak
    // into a test run.
    command
        .env(
            "CCH_PRACTICE_CLI_CONFIG",
            "/nonexistent/cch-practice-cli/config.toml",
        )
        .env_remove("CCH_PRACTICE_ACCOUNT");
    command
}

fn stdout_json(command: &mut Command) -> serde_json::Result<Value> {
    let output = command.assert().success().get_output().stdout.clone();
    serde_json::from_slice(&output)
}

#[test]
fn api_list_prints_the_whole_catalog_as_json() {
    let listing = stdout_json(cli().args(["api", "list"])).unwrap();
    assert_eq!(listing["apiCount"], 64);
    assert_eq!(listing["listedApiCount"], 32);
    assert_eq!(listing["operationCount"], 1363);
}

#[test]
fn api_describe_works_without_an_account() {
    let described =
        stdout_json(cli().args(["api", "describe", "billing", "get-open-invoices"])).unwrap();
    assert_eq!(described["method"], "POST");
    assert_eq!(
        described["urlTemplate"],
        "https://api.cchaxcess.com/api/PracticeService/v1.0/Practice/OpenInvoices"
    );
}

#[test]
fn pretty_flag_indents_the_output() {
    cli()
        .args(["api", "search", "favorite", "--pretty"])
        .assert()
        .success()
        .stdout(predicate::str::contains("\n  \"count\": 2"));
}

#[test]
fn help_lists_every_api_as_a_subcommand() {
    let assertion = cli().arg("--help").assert().success();
    let help = String::from_utf8(assertion.get_output().stdout.clone()).unwrap();
    for api in [
        "client",
        "time-capture",
        "workflow-task",
        "audit-engagement-v2",
        "time-capture-transactions",
        "practice-invoicing",
    ] {
        assert!(help.contains(&format!("\n  {api} ")), "missing {api}");
    }
}

#[test]
fn operation_help_shows_its_parameters_and_request_line() {
    cli()
        .args(["staff", "get-signer-by-staff-guid", "--help"])
        .assert()
        .success()
        .stdout(predicate::str::contains("--staffguid <STAFFGUID>"))
        .stdout(predicate::str::contains(
            "GET /api/StaffService/v1.0/Staff/{STAFFGUID}/Signer",
        ));
}

#[test]
fn calling_an_operation_without_an_account_is_a_usage_error() {
    cli()
        .args(["firm", "get-all-firm-offices-within-the-firm"])
        .assert()
        .code(2)
        .stdout(predicate::str::is_empty())
        .stderr(predicate::str::contains("\"kind\":\"usage\""))
        .stderr(predicate::str::contains("no account selected"));
}

#[test]
fn unknown_operation_is_a_json_usage_error_not_clap_text_on_stdout() {
    let assertion = cli().args(["client", "does-not-exist"]).assert().code(2);
    let stderr = String::from_utf8(assertion.get_output().stderr.clone()).unwrap();
    let envelope: Value = serde_json::from_str(stderr.trim()).unwrap();
    assert_eq!(envelope["kind"], "usage");
}

#[test]
fn account_list_is_empty_on_a_fresh_machine() {
    let listing = stdout_json(cli().args(["account", "list"])).unwrap();
    assert_eq!(listing["accounts"], serde_json::json!([]));
    assert!(listing["default"].is_null());
}

#[test]
fn account_add_rejects_a_cleartext_remote_redirect_uri_before_asking_for_secrets() {
    cli()
        .args([
            "account",
            "add",
            "prod",
            "--client-id",
            "cid",
            "--redirect-uri",
            "http://relay.example.com/callback",
        ])
        .write_stdin("")
        .assert()
        .code(2)
        .stderr(predicate::str::contains("must use https"));
}

#[test]
fn account_add_refuses_to_run_non_interactively_without_secrets() {
    cli()
        .args([
            "account",
            "add",
            "prod",
            "--client-id",
            "cid",
            "--redirect-uri",
            "https://localhost:8765/callback",
        ])
        .env_remove("CCH_PRACTICE_CLI_CLIENT_SECRET")
        .env_remove("CCH_PRACTICE_CLI_INTEGRATOR_KEY")
        .write_stdin("")
        .assert()
        .code(2)
        .stderr(predicate::str::contains("CCH_PRACTICE_CLI_CLIENT_SECRET"));
}
