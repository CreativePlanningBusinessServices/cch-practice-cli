use super::*;
use crate::secrets::MemoryStore;

fn add_args(alias: &str) -> AddArgs {
    AddArgs {
        alias: alias.into(),
        client_id: format!("{alias}-client"),
        client_secret: "s3cret".into(),
        integrator_key: "integrator".into(),
        redirect_uri: "https://localhost:8765/callback".into(),
        scopes: account::DEFAULT_SCOPES.into(),
        relay_port: authcode::DEFAULT_PORT,
        paste: false,
    }
}

fn token() -> TokenResponse {
    TokenResponse {
        access_token: "access".into(),
        expires_in: 3600,
        refresh_token: Some("refresh".into()),
    }
}

#[test]
fn first_saved_account_becomes_the_default_and_later_ones_do_not() {
    let dir = tempfile::tempdir().unwrap();
    let config_path = dir.path().join("config.toml");
    let store = MemoryStore::default();

    let first = save_account(&config_path, &store, &add_args("prod"), &token()).unwrap();
    assert_eq!(first["default"], true);
    let second = save_account(&config_path, &store, &add_args("sandbox"), &token()).unwrap();
    assert_eq!(second["default"], false);

    let listing = list(&config_path).unwrap();
    assert_eq!(listing["default"], "prod");
    assert_eq!(listing["accounts"].as_array().unwrap().len(), 2);
    assert_eq!(listing["accounts"][0]["clientId"], "prod-client");
}

#[test]
fn saving_stores_secrets_and_caches_the_access_token() {
    let dir = tempfile::tempdir().unwrap();
    let config_path = dir.path().join("config.toml");
    let store = MemoryStore::default();
    save_account(&config_path, &store, &add_args("prod"), &token()).unwrap();

    let secrets = store.get("prod").unwrap().unwrap();
    assert_eq!(secrets.client_secret, "s3cret");
    assert_eq!(secrets.integrator_key, "integrator");
    assert_eq!(secrets.refresh_token.as_deref(), Some("refresh"));
    let cached = store.get_token("prod").unwrap().unwrap();
    assert_eq!(cached.access_token, "access");
    assert!(cached.is_valid_at(now_epoch()));
}

#[test]
fn listing_never_includes_secrets() {
    let dir = tempfile::tempdir().unwrap();
    let config_path = dir.path().join("config.toml");
    let store = MemoryStore::default();
    save_account(&config_path, &store, &add_args("prod"), &token()).unwrap();

    let listing = list(&config_path).unwrap().to_string();
    for secret in ["s3cret", "integrator", "refresh", "access"] {
        assert!(!listing.contains(&format!("\"{secret}\"")));
    }
    let on_disk = std::fs::read_to_string(&config_path).unwrap();
    assert!(!on_disk.contains("s3cret"));
    assert!(!on_disk.contains("integrator"));
}

#[test]
fn set_default_switches_between_known_aliases_only() {
    let dir = tempfile::tempdir().unwrap();
    let config_path = dir.path().join("config.toml");
    let store = MemoryStore::default();
    save_account(&config_path, &store, &add_args("prod"), &token()).unwrap();
    save_account(&config_path, &store, &add_args("sandbox"), &token()).unwrap();

    assert_eq!(
        set_default(&config_path, "sandbox").unwrap()["default"],
        "sandbox"
    );
    assert_eq!(list(&config_path).unwrap()["default"], "sandbox");
    assert!(matches!(
        set_default(&config_path, "nope"),
        Err(CliError::Usage(_))
    ));
}

#[test]
fn remove_deletes_config_entry_secrets_and_default() {
    let dir = tempfile::tempdir().unwrap();
    let config_path = dir.path().join("config.toml");
    let store = MemoryStore::default();
    save_account(&config_path, &store, &add_args("prod"), &token()).unwrap();

    remove(&config_path, &store, "prod").unwrap();
    assert!(store.get("prod").unwrap().is_none());
    assert!(store.get_token("prod").unwrap().is_none());
    let listing = list(&config_path).unwrap();
    assert!(listing["default"].is_null());
    assert_eq!(listing["accounts"], json!([]));
    assert!(matches!(
        remove(&config_path, &store, "prod"),
        Err(CliError::Usage(_))
    ));
}

#[test]
fn re_adding_an_alias_replaces_its_secrets_and_keeps_it_default() {
    let dir = tempfile::tempdir().unwrap();
    let config_path = dir.path().join("config.toml");
    let store = MemoryStore::default();
    save_account(&config_path, &store, &add_args("prod"), &token()).unwrap();

    let mut rotated = add_args("prod");
    rotated.client_secret = "new-secret".into();
    let result = save_account(&config_path, &store, &rotated, &token()).unwrap();
    assert_eq!(result["default"], true);
    assert_eq!(
        store.get("prod").unwrap().unwrap().client_secret,
        "new-secret"
    );
}

#[test]
fn failed_secret_removal_keeps_the_alias_so_it_can_be_retried() {
    let dir = tempfile::tempdir().unwrap();
    let config_path = dir.path().join("config.toml");
    let store = MemoryStore::default();
    save_account(&config_path, &store, &add_args("prod"), &token()).unwrap();

    store
        .fail_deletes
        .store(true, std::sync::atomic::Ordering::SeqCst);
    assert!(matches!(
        remove(&config_path, &store, "prod"),
        Err(CliError::Auth(_))
    ));
    assert_eq!(list(&config_path).unwrap()["accounts"][0]["alias"], "prod");
    assert_eq!(list(&config_path).unwrap()["default"], "prod");

    store
        .fail_deletes
        .store(false, std::sync::atomic::Ordering::SeqCst);
    remove(&config_path, &store, "prod").unwrap();
    assert_eq!(store.get("prod").unwrap().map(|_| ()), None);
    assert_eq!(list(&config_path).unwrap()["accounts"], json!([]));
}
