use std::path::Path;

use serde_json::{Value, json};

use crate::config::Config;
use crate::error::CliError;

const VALID_KEYS: [&str; 1] = ["default_account"];

/// Returns the effective value of `key`, or of every key when none is given.
///
/// # Errors
///
/// Returns [`CliError::Usage`] if the config cannot be loaded or `key` is not a valid key.
pub fn get(config_path: &Path, key: Option<&str>) -> Result<Value, CliError> {
    let config = Config::load(config_path)?;
    match key {
        None | Some("default_account") => Ok(json!({"default_account": config.default_account})),
        Some(unknown_key) => Err(unknown_key_error(unknown_key)),
    }
}

/// Sets `key` to `value` and saves the config.
///
/// # Errors
///
/// Returns [`CliError::Usage`] if the config cannot be loaded or saved, `key` is not a valid key,
/// or `value` is not a registered account alias.
pub fn set(config_path: &Path, key: &str, value: &str) -> Result<Value, CliError> {
    if key != "default_account" {
        return Err(unknown_key_error(key));
    }
    let mut config = Config::load(config_path)?;
    if !config.accounts.contains_key(value) {
        return Err(CliError::Usage(format!(
            "unknown account alias '{value}'; run `cch-practice-cli account list`"
        )));
    }
    config.default_account = Some(value.to_string());
    config.save(config_path)?;
    Ok(json!({"default_account": value}))
}

fn unknown_key_error(key: &str) -> CliError {
    CliError::Usage(format!(
        "unknown config key '{key}'; valid keys are: {}",
        VALID_KEYS.join(", ")
    ))
}
