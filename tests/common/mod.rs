#![allow(dead_code)] // helpers are shared across test binaries; not every binary uses every helper

use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use cch_practice_cli::auth::TokenProvider;
use cch_practice_cli::client::PracticeClient;
use cch_practice_cli::error::CliError;
use wiremock::MockServer;

pub const TEST_INTEGRATOR_KEY: &str = "TEST_INTEGRATOR_KEY";

/// Hands out `TEST_TOKEN_<n>`, where `n` counts how many times the token was invalidated, so a
/// test can tell a retried request apart from the first one.
#[derive(Default)]
pub struct CountingToken {
    invalidations: AtomicUsize,
}

impl TokenProvider for CountingToken {
    fn access_token<'life>(
        &'life self,
    ) -> Pin<Box<dyn Future<Output = Result<String, CliError>> + Send + 'life>> {
        let generation = self.invalidations.load(Ordering::SeqCst);
        Box::pin(async move { Ok(format!("TEST_TOKEN_{generation}")) })
    }

    fn invalidate(&self) {
        self.invalidations.fetch_add(1, Ordering::SeqCst);
    }
}

pub fn client_for(server: &MockServer) -> PracticeClient {
    PracticeClient::new(
        reqwest::Client::new(),
        &server.uri(),
        Arc::new(CountingToken::default()),
        TEST_INTEGRATOR_KEY.to_string(),
    )
}
