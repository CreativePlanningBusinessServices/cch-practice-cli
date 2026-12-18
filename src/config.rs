use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::error::CliError;

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Config {
    pub default_account: Option<String>,
    #[serde(default)]
    pub accounts: BTreeMap<String, AccountEntry>,
}

/// The non-secret half of an account. The client secret, integrator key and refresh token live
/// in the OS keychain.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccountEntry {
    pub client_id: String,
    pub redirect_uri: String,
    pub scopes: String,
}

impl Config {
    /// Loads the config at `path`, or an empty default config if the file does not exist.
    ///
    /// # Errors
    ///
    /// Returns [`CliError::Usage`] if the file cannot be read or is not valid config TOML.
    pub fn load(path: &Path) -> Result<Config, CliError> {
        if !path.exists() {
            return Ok(Config::default());
        }
        let raw = std::fs::read_to_string(path).map_err(|read_error| {
            CliError::Usage(format!(
                "cannot read config {}: {read_error}",
                path.display()
            ))
        })?;
        toml::from_str(&raw).map_err(|parse_error| {
            CliError::Usage(format!("invalid config {}: {parse_error}", path.display()))
        })
    }

    /// Writes the config to `path`, creating parent directories as needed.
    ///
    /// # Errors
    ///
    /// Returns [`CliError::Usage`] if a directory cannot be created, the config cannot be
    /// serialized, or the file cannot be written.
    pub fn save(&self, path: &Path) -> Result<(), CliError> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|io_error| {
                CliError::Usage(format!("cannot create {}: {io_error}", parent.display()))
            })?;
        }
        let raw = toml::to_string_pretty(self).map_err(|serialize_error| {
            CliError::Usage(format!("cannot serialize config: {serialize_error}"))
        })?;
        std::fs::write(path, raw).map_err(|io_error| {
            CliError::Usage(format!("cannot write {}: {io_error}", path.display()))
        })
    }

    /// Picks the account alias to use: `flag`, else `env`, else the configured default.
    ///
    /// # Errors
    ///
    /// Returns [`CliError::Usage`] if no alias is selected by any of those, or if the selected
    /// alias is not a registered account.
    pub fn resolve_alias(&self, flag: Option<&str>, env: Option<&str>) -> Result<String, CliError> {
        let alias = flag
            .map(str::to_string)
            .or_else(|| env.map(str::to_string))
            .or_else(|| self.default_account.clone())
            .ok_or_else(|| CliError::Usage(
                "no account selected: pass --account, set CCH_PRACTICE_ACCOUNT, or run `cch-practice-cli account set-default`".into()))?;
        if !self.accounts.contains_key(&alias) {
            return Err(CliError::Usage(format!(
                "unknown account alias '{alias}'; run `cch-practice-cli account list`"
            )));
        }
        Ok(alias)
    }
}

/// Path of the config file: `CCH_PRACTICE_CLI_CONFIG` when set (tests and sandboxes), otherwise
/// the platform's per-user config directory.
///
/// # Errors
///
/// Returns [`CliError::Usage`] if the user's home directory cannot be determined.
pub fn default_config_path() -> Result<PathBuf, CliError> {
    if let Ok(explicit) = std::env::var("CCH_PRACTICE_CLI_CONFIG")
        && !explicit.is_empty()
    {
        return Ok(PathBuf::from(explicit));
    }
    let dirs = directories::ProjectDirs::from("com", "CreativePlanning", "cch-practice-cli")
        .ok_or_else(|| {
            CliError::Usage("cannot determine the home directory for the config file".into())
        })?;
    Ok(dirs.config_dir().join("config.toml"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_config() -> Config {
        let mut config = Config::default();
        for alias in ["prod", "sandbox"] {
            config.accounts.insert(
                alias.into(),
                AccountEntry {
                    client_id: format!("{alias}-client"),
                    redirect_uri: "https://localhost:8765/callback".into(),
                    scopes: crate::account::DEFAULT_SCOPES.into(),
                },
            );
        }
        config.default_account = Some("prod".into());
        config
    }

    #[test]
    fn config_round_trips_through_toml_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("nested").join("config.toml");
        sample_config().save(&path).unwrap();
        let loaded = Config::load(&path).unwrap();
        assert_eq!(loaded.default_account.as_deref(), Some("prod"));
        assert_eq!(loaded.accounts["sandbox"].client_id, "sandbox-client");
        assert_eq!(
            loaded.accounts["prod"].redirect_uri,
            "https://localhost:8765/callback"
        );
    }

    #[test]
    fn missing_config_file_loads_as_default() {
        let dir = tempfile::tempdir().unwrap();
        let loaded = Config::load(&dir.path().join("nope.toml")).unwrap();
        assert_eq!(loaded.accounts.len(), 0);
    }

    #[test]
    fn alias_resolution_prefers_flag_then_env_then_default() {
        let config = sample_config();
        assert_eq!(
            config
                .resolve_alias(Some("sandbox"), Some("ignored"))
                .unwrap(),
            "sandbox"
        );
        assert_eq!(
            config.resolve_alias(None, Some("sandbox")).unwrap(),
            "sandbox"
        );
        assert_eq!(config.resolve_alias(None, None).unwrap(), "prod");
        assert!(matches!(
            config.resolve_alias(Some("nope"), None),
            Err(CliError::Usage(_))
        ));
        assert!(matches!(
            Config::default().resolve_alias(None, None),
            Err(CliError::Usage(_))
        ));
    }
}
