pub const DEFAULT_API_BASE: &str = "https://api.cchaxcess.com";
pub const DEFAULT_LOGIN_BASE: &str = "https://login.cchaxcess.com/ps/auth/v1.0/core";
pub const DEVELOPER_PORTAL: &str = "https://developers.cchaxcess.com";

/// Requested at login unless `account add --scope` overrides it. `offline_access` is what makes
/// the token endpoint return a refresh token; `CCHAxcess_data_writeaccess` covers reads and
/// writes of firm data.
pub const DEFAULT_SCOPES: &str =
    "openid offline_access IDInfo CCHAxcess_Profile CCHAxcess_data_writeaccess";

/// Every published API hangs off one gateway host. `CCH_PRACTICE_API_BASE` exists so tests and
/// local mocks can redirect the whole CLI.
#[must_use]
pub fn api_base() -> String {
    base_from_env("CCH_PRACTICE_API_BASE", DEFAULT_API_BASE)
}

#[must_use]
pub fn login_base() -> String {
    base_from_env("CCH_PRACTICE_LOGIN_BASE", DEFAULT_LOGIN_BASE)
}

#[must_use]
pub fn authorize_url() -> String {
    format!("{}/connect/authorize", login_base())
}

#[must_use]
pub fn token_url() -> String {
    format!("{}/connect/token", login_base())
}

fn base_from_env(variable: &str, default: &str) -> String {
    std::env::var(variable).map_or_else(
        |_| default.to_string(),
        |base| base.trim_end_matches('/').to_string(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn oauth_urls_hang_off_the_login_base() {
        assert!(authorize_url().ends_with("/connect/authorize"));
        assert!(token_url().ends_with("/connect/token"));
    }

    #[test]
    fn default_scopes_request_a_refresh_token() {
        assert!(
            DEFAULT_SCOPES
                .split(' ')
                .any(|scope| scope == "offline_access")
        );
    }
}
