use serde::{Deserialize, Serialize};

use crate::error::CliError;

/// Everything secret about one account. The client id is not secret and lives in the config
/// file. CCH rotates the refresh token on every use, so the stored one is rewritten after each
/// refresh.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccountSecrets {
    pub client_secret: String,
    pub integrator_key: String,
    pub refresh_token: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CachedToken {
    pub access_token: String,
    pub expires_at_epoch: u64,
}

impl CachedToken {
    const LEEWAY_SECONDS: u64 = 60;

    #[must_use]
    pub fn is_valid_at(&self, now_epoch: u64) -> bool {
        self.expires_at_epoch > now_epoch + Self::LEEWAY_SECONDS
    }
}

/// Storage for per-alias credentials and cached tokens.
///
/// Implementations should report failures as [`CliError::Auth`], which callers surface with the
/// auth exit code. A missing entry is never an error: reads return `Ok(None)` and deletes return
/// `Ok(())`, so callers can treat "nothing stored" as an ordinary state.
pub trait SecretStore: Send + Sync {
    /// Returns the stored account credentials for `alias`, if any.
    ///
    /// # Errors
    ///
    /// Implementations should return an error if the store cannot be reached or read, or if an
    /// entry exists for `alias` but cannot be parsed. They should return `Ok(None)` when no entry
    /// exists.
    fn get(&self, alias: &str) -> Result<Option<AccountSecrets>, CliError>;
    /// Stores the account credentials for `alias`, replacing any existing ones.
    ///
    /// # Errors
    ///
    /// Implementations should return an error if the credentials cannot be persisted, and must not
    /// report success unless a later `get` would return them.
    fn set(&self, alias: &str, secrets: &AccountSecrets) -> Result<(), CliError>;
    /// Deletes everything stored for `alias`: its account credentials, cached access token and
    /// TBA credentials.
    ///
    /// # Errors
    ///
    /// Implementations should return an error if the store cannot be reached or an existing entry
    /// cannot be removed. They should return `Ok(())` when there is nothing to delete.
    fn delete(&self, alias: &str) -> Result<(), CliError>;
    /// Returns the cached access token for `alias`, if any.
    ///
    /// # Errors
    ///
    /// Implementations should return an error if the store cannot be reached or read, or if an
    /// entry exists for `alias` but cannot be parsed. They should return `Ok(None)` when no token
    /// is cached.
    fn get_token(&self, alias: &str) -> Result<Option<CachedToken>, CliError>;
    /// Caches an access token for `alias`, replacing any existing one.
    ///
    /// # Errors
    ///
    /// Implementations should return an error if the token cannot be persisted, and must not
    /// report success unless a later `get_token` would return it.
    fn set_token(&self, alias: &str, token: &CachedToken) -> Result<(), CliError>;
    /// Deletes the cached access token for `alias`.
    ///
    /// # Errors
    ///
    /// Implementations should return an error if the store cannot be reached or an existing token
    /// cannot be removed. They should return `Ok(())` when no token is cached.
    fn delete_token(&self, alias: &str) -> Result<(), CliError>;
}

/// [`SecretStore`] backed by the operating system's keychain (macOS Keychain, Windows Credential
/// Manager, or the Linux secret service).
///
/// Every failure surfaces as [`CliError::Auth`]: the keychain being unavailable, a read or write
/// being rejected, or an entry that does not parse. On Windows, payloads too large for one
/// credential are split across chunked entries transparently.
pub struct KeyringStore;

const KEYRING_SERVICE: &str = "cch-practice-cli";

/// Windows Credential Manager caps one credential's blob at CRED_MAX_CREDENTIAL_BLOB_SIZE
/// (2560) bytes, and the keyring crate stores the password UTF-16 encoded, so a single entry
/// holds at most 1280 UTF-16 code units. A cached JWT access token blows through that, so on
/// Windows payloads over this budget are split
/// across `<user>#chunk<i>` entries, with the main entry holding a marker that records the
/// chunk count. The threshold leaves headroom under the ceiling. macOS and Linux keychains
/// have no such limit, so there they store the payload in one entry as they always have.
///
/// The chunking code itself is platform-independent so it compiles and is tested on every target;
/// callers gate its use on `cfg!(windows)`.
const MAX_ENTRY_UTF16_UNITS: usize = 1024;

/// What the main entry holds when the payload is chunked. `deny_unknown_fields` plus the
/// distinctive field name guarantee no real payload (`AccountSecrets` or `CachedToken`,
/// both carry other required fields) can ever parse as a marker.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ChunkMarker {
    #[serde(rename = "cch-practice-cli-chunk-count")]
    chunk_count: usize,
}

fn utf16_len(text: &str) -> usize {
    text.encode_utf16().count()
}

/// Splits on char boundaries, packing each chunk with as many chars as fit in `max_units`
/// UTF-16 code units. Concatenating the chunks in order reproduces the input exactly.
fn split_utf16_chunks(payload: &str, max_units: usize) -> Vec<String> {
    let mut chunks = Vec::new();
    let mut current = String::new();
    let mut current_units = 0;
    for character in payload.chars() {
        let character_units = character.len_utf16();
        if current_units + character_units > max_units {
            chunks.push(std::mem::take(&mut current));
            current_units = 0;
        }
        current.push(character);
        current_units += character_units;
    }
    if !current.is_empty() {
        chunks.push(current);
    }
    chunks
}

impl KeyringStore {
    fn entry(user: &str) -> Result<keyring::Entry, CliError> {
        keyring::Entry::new(KEYRING_SERVICE, user).map_err(|keyring_error| {
            CliError::Auth(format!("keychain unavailable: {keyring_error}"))
        })
    }

    fn read<T: for<'de> Deserialize<'de>>(user: &str) -> Result<Option<T>, CliError> {
        let raw = match Self::entry(user)?.get_password() {
            Ok(raw) => raw,
            Err(keyring::Error::NoEntry) => return Ok(None),
            Err(keyring_error) => {
                return Err(CliError::Auth(format!(
                    "keychain read failed: {keyring_error}"
                )));
            }
        };
        let payload = Self::resolve_payload(user, raw)?;
        serde_json::from_str(&payload)
            .map(Some)
            .map_err(|parse_error| {
                CliError::Auth(format!("corrupt keychain entry '{user}': {parse_error}"))
            })
    }

    /// Off Windows nothing ever writes a chunk marker, so the stored entry is the payload.
    fn resolve_payload(user: &str, raw: String) -> Result<String, CliError> {
        if !cfg!(windows) {
            return Ok(raw);
        }
        match serde_json::from_str::<ChunkMarker>(&raw) {
            Ok(marker) => Self::read_chunks(user, marker.chunk_count),
            Err(_) => Ok(raw),
        }
    }

    fn read_chunks(user: &str, chunk_count: usize) -> Result<String, CliError> {
        let mut payload = String::new();
        for chunk_index in 0..chunk_count {
            let chunk_user = format!("{user}#chunk{chunk_index}");
            match Self::entry(&chunk_user)?.get_password() {
                Ok(chunk) => payload.push_str(&chunk),
                Err(keyring_error) => {
                    return Err(CliError::Auth(format!(
                        "keychain read failed for chunk '{chunk_user}': {keyring_error}"
                    )));
                }
            }
        }
        Ok(payload)
    }

    fn serialize_entry<T: Serialize>(value: &T) -> Result<String, CliError> {
        serde_json::to_string(value).map_err(|serialize_error| {
            CliError::Auth(format!(
                "cannot serialize keychain entry: {serialize_error}"
            ))
        })
    }

    fn write<T: Serialize>(user: &str, value: &T) -> Result<(), CliError> {
        let payload = Self::serialize_entry(value)?;
        Self::write_payload(user, &payload)
    }

    fn write_payload(user: &str, payload: &str) -> Result<(), CliError> {
        // Only Windows Credential Manager caps the blob size, so everywhere else the payload
        // goes into one entry — no chunk writes, and no chunk sweep probing the keychain.
        if !cfg!(windows) {
            return Self::write_entry(user, payload);
        }
        if utf16_len(payload) <= MAX_ENTRY_UTF16_UNITS {
            Self::write_entry(user, payload)?;
            Self::remove_chunks_from(user, 0)
        } else {
            let chunks = split_utf16_chunks(payload, MAX_ENTRY_UTF16_UNITS);
            let marker = Self::serialize_entry(&ChunkMarker {
                chunk_count: chunks.len(),
            })?;
            // Chunks land before the marker so a write that dies partway leaves the main
            // entry pointing at whatever was stored before, never at missing chunks.
            for (chunk_index, chunk) in chunks.iter().enumerate() {
                Self::write_entry(&format!("{user}#chunk{chunk_index}"), chunk)?;
            }
            Self::write_entry(user, &marker)?;
            Self::remove_chunks_from(user, chunks.len())
        }
    }

    fn write_entry(user: &str, payload: &str) -> Result<(), CliError> {
        Self::entry(user)?
            .set_password(payload)
            .map_err(|keyring_error| {
                CliError::Auth(format!("keychain write failed: {keyring_error}"))
            })
    }

    /// Deletes chunk entries from `first_chunk_index` up to the first missing one — the
    /// stale tail left behind when a value shrinks or stops being chunked. Nothing off Windows
    /// ever wrote a chunk entry, so there is none to sweep.
    fn remove_chunks_from(user: &str, first_chunk_index: usize) -> Result<(), CliError> {
        if !cfg!(windows) {
            return Ok(());
        }
        let mut chunk_index = first_chunk_index;
        loop {
            let chunk_user = format!("{user}#chunk{chunk_index}");
            match Self::entry(&chunk_user)?.delete_credential() {
                Ok(()) => chunk_index += 1,
                Err(keyring::Error::NoEntry) => return Ok(()),
                Err(keyring_error) => {
                    return Err(CliError::Auth(format!(
                        "keychain delete failed: {keyring_error}"
                    )));
                }
            }
        }
    }

    fn remove(user: &str) -> Result<(), CliError> {
        match Self::entry(user)?.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Self::remove_chunks_from(user, 0),
            Err(keyring_error) => Err(CliError::Auth(format!(
                "keychain delete failed: {keyring_error}"
            ))),
        }
    }
}

impl SecretStore for KeyringStore {
    fn get(&self, alias: &str) -> Result<Option<AccountSecrets>, CliError> {
        KeyringStore::read(alias)
    }
    fn set(&self, alias: &str, secrets: &AccountSecrets) -> Result<(), CliError> {
        KeyringStore::write(alias, secrets)
    }
    fn delete(&self, alias: &str) -> Result<(), CliError> {
        KeyringStore::remove(alias)?;
        KeyringStore::remove(&format!("{alias}#token"))
    }
    fn get_token(&self, alias: &str) -> Result<Option<CachedToken>, CliError> {
        KeyringStore::read(&format!("{alias}#token"))
    }
    fn set_token(&self, alias: &str, token: &CachedToken) -> Result<(), CliError> {
        KeyringStore::write(&format!("{alias}#token"), token)
    }
    fn delete_token(&self, alias: &str) -> Result<(), CliError> {
        KeyringStore::remove(&format!("{alias}#token"))
    }
}

/// Test-only [`SecretStore`] implementation, shared by the unit tests across modules through the
/// `pub(crate)` re-export below.
#[cfg(test)]
mod memory {
    use std::collections::HashMap;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Mutex, MutexGuard};

    use serde::{Deserialize, Serialize};

    use super::{AccountSecrets, CachedToken, CliError, KeyringStore, SecretStore};

    /// In-memory [`SecretStore`] for tests. Nothing is persisted. An operation fails only if an
    /// entry cannot be (de)serialized.
    #[derive(Default)]
    pub struct MemoryStore {
        entries: Mutex<HashMap<String, String>>,
        /// When set, `delete` and `delete_token` fail the way a locked keychain would.
        pub fail_deletes: AtomicBool,
    }

    impl MemoryStore {
        // A poisoned lock means another thread panicked mid-operation, so panicking here too is
        // deliberate: it surfaces that failure instead of running on possibly inconsistent state.
        fn entries(&self) -> MutexGuard<'_, HashMap<String, String>> {
            self.entries
                .lock()
                .expect("in-memory secret store lock is poisoned")
        }

        fn read<T: for<'de> Deserialize<'de>>(&self, key: &str) -> Result<Option<T>, CliError> {
            self.entries()
                .get(key)
                .map(|raw| {
                    serde_json::from_str(raw).map_err(|parse_error| {
                        CliError::Auth(format!("corrupt in-memory entry '{key}': {parse_error}"))
                    })
                })
                .transpose()
        }

        fn write<T: Serialize>(&self, key: &str, value: &T) -> Result<(), CliError> {
            let payload = KeyringStore::serialize_entry(value)?;
            self.entries().insert(key.into(), payload);
            Ok(())
        }

        fn refuse_if_failing(&self) -> Result<(), CliError> {
            if self.fail_deletes.load(Ordering::SeqCst) {
                return Err(CliError::Auth("keychain delete failed: locked".into()));
            }
            Ok(())
        }
    }

    impl SecretStore for MemoryStore {
        fn get(&self, alias: &str) -> Result<Option<AccountSecrets>, CliError> {
            self.read(alias)
        }
        fn set(&self, alias: &str, secrets: &AccountSecrets) -> Result<(), CliError> {
            self.write(alias, secrets)
        }
        fn delete(&self, alias: &str) -> Result<(), CliError> {
            self.refuse_if_failing()?;
            let mut entries = self.entries();
            entries.remove(alias);
            entries.remove(&format!("{alias}#token"));
            Ok(())
        }
        fn get_token(&self, alias: &str) -> Result<Option<CachedToken>, CliError> {
            self.read(&format!("{alias}#token"))
        }
        fn set_token(&self, alias: &str, token: &CachedToken) -> Result<(), CliError> {
            self.write(&format!("{alias}#token"), token)
        }
        fn delete_token(&self, alias: &str) -> Result<(), CliError> {
            self.refuse_if_failing()?;
            self.entries().remove(&format!("{alias}#token"));
            Ok(())
        }
    }
}

#[cfg(test)]
pub(crate) use memory::MemoryStore;

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_secrets() -> AccountSecrets {
        AccountSecrets {
            client_secret: "client-secret".into(),
            integrator_key: "integrator-key".into(),
            refresh_token: Some("refresh".into()),
        }
    }

    #[test]
    fn memory_store_round_trips_secrets_and_tokens() {
        let store = MemoryStore::default();
        store.set("prod", &sample_secrets()).unwrap();
        let stored = store.get("prod").unwrap().expect("stored");
        assert_eq!(stored.integrator_key, "integrator-key");
        assert_eq!(stored.refresh_token.as_deref(), Some("refresh"));
        assert!(store.get("absent").unwrap().is_none());

        let token = CachedToken {
            access_token: "tok".into(),
            expires_at_epoch: 999,
        };
        store.set_token("prod", &token).unwrap();
        assert_eq!(
            store.get_token("prod").unwrap().unwrap().access_token,
            "tok"
        );
        store.delete("prod").unwrap();
        assert!(store.get("prod").unwrap().is_none());
        assert!(store.get_token("prod").unwrap().is_none());
    }

    #[test]
    fn cached_token_expiry_check_uses_leeway() {
        let now = 1_000_000;
        let live = CachedToken {
            access_token: "a".into(),
            expires_at_epoch: now + 120,
        };
        let stale = CachedToken {
            access_token: "b".into(),
            expires_at_epoch: now + 10,
        };
        assert!(live.is_valid_at(now));
        assert!(!stale.is_valid_at(now));
    }

    #[test]
    fn split_utf16_chunks_round_trips_and_respects_the_unit_budget() {
        let payload = "x".repeat(2500);
        let chunks = split_utf16_chunks(&payload, 1024);
        assert_eq!(chunks.len(), 3);
        assert!(chunks.iter().all(|chunk| utf16_len(chunk) <= 1024));
        assert_eq!(chunks.concat(), payload);

        let exact = "y".repeat(1024);
        assert_eq!(split_utf16_chunks(&exact, 1024), vec![exact.clone()]);
    }

    #[test]
    fn chunk_marker_is_never_confused_with_real_payloads() {
        let secrets = serde_json::to_string(&sample_secrets()).unwrap();
        let token = serde_json::to_string(&CachedToken {
            access_token: "tok".into(),
            expires_at_epoch: 999,
        })
        .unwrap();
        for raw in [&secrets, &token] {
            assert!(serde_json::from_str::<ChunkMarker>(raw).is_err());
        }

        let marker = serde_json::to_string(&ChunkMarker { chunk_count: 3 }).unwrap();
        assert!(serde_json::from_str::<AccountSecrets>(&marker).is_err());
        assert!(serde_json::from_str::<CachedToken>(&marker).is_err());
    }
}
