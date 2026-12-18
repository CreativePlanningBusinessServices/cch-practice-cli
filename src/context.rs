use std::path::Path;
use std::sync::Arc;

use crate::account;
use crate::auth::authcode::AuthCodeProvider;
use crate::client::PracticeClient;
use crate::config::Config;
use crate::error::CliError;
use crate::secrets::{KeyringStore, SecretStore};

pub struct AccountContext {
    pub alias: String,
    pub client: PracticeClient,
}

/// Builds the [`AccountContext`] for the selected account from the on-disk config and the OS
/// keychain. The account is chosen as in [`Config::resolve_alias`]: `alias_flag`, then the
/// `CCH_PRACTICE_ACCOUNT` environment variable, then the configured default.
///
/// # Errors
///
/// Returns [`CliError::Usage`] if the config cannot be located or loaded, or no valid account is
/// selected. Returns [`CliError::Auth`] if the account has no stored credentials or the keychain
/// fails.
pub fn context_for(alias_flag: Option<&str>) -> Result<AccountContext, CliError> {
    let config_path = crate::config::default_config_path()?;
    let config = Config::load(&config_path)?;
    let env_alias = std::env::var("CCH_PRACTICE_ACCOUNT").ok();
    let alias = config.resolve_alias(alias_flag, env_alias.as_deref())?;
    let store: Arc<dyn SecretStore> = Arc::new(KeyringStore);
    let client = client_for(&config, &config_path, &alias, store)?;
    Ok(AccountContext { alias, client })
}

pub(crate) fn client_for(
    config: &Config,
    config_path: &Path,
    alias: &str,
    store: Arc<dyn SecretStore>,
) -> Result<PracticeClient, CliError> {
    let entry = config.accounts.get(alias).ok_or_else(|| {
        CliError::Usage(format!(
            "unknown account alias '{alias}'; run `cch-practice-cli account list`"
        ))
    })?;
    let secrets = store.get(alias)?.ok_or_else(|| {
        CliError::Auth(format!(
            "no credentials stored for '{alias}'; run `cch-practice-cli account add`"
        ))
    })?;
    let refresh_lock_path = config_path
        .parent()
        .map(|directory| directory.join(format!("{alias}.refresh.lock")));
    let provider = AuthCodeProvider::new(
        reqwest::Client::new(),
        alias.to_string(),
        account::token_url(),
        entry.client_id.clone(),
        store,
        refresh_lock_path,
    );
    Ok(PracticeClient::new(
        reqwest::Client::new(),
        &account::api_base(),
        Arc::new(provider),
        secrets.integrator_key,
    ))
}
