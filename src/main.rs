use std::process::ExitCode;

#[tokio::main]
async fn main() -> ExitCode {
    ExitCode::from(cch_practice_cli::cli::cli_main().await)
}
