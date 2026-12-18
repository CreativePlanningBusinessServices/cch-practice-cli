use serde_json::{Value, json};

#[derive(Debug, thiserror::Error)]
pub enum CliError {
    #[error("{message}")]
    Api {
        status: u16,
        message: String,
        details: Vec<Value>,
        correlation_id: Option<String>,
    },
    #[error("{0}")]
    Usage(String),
    #[error("{0}")]
    Auth(String),
    #[error("{0}")]
    Network(String),
}

impl CliError {
    #[must_use]
    pub fn exit_code(&self) -> u8 {
        match self {
            CliError::Api { .. } => 1,
            CliError::Usage(_) => 2,
            CliError::Auth(_) => 3,
            CliError::Network(_) => 4,
        }
    }

    #[must_use]
    pub fn to_json(&self) -> Value {
        match self {
            CliError::Api {
                status,
                message,
                details,
                correlation_id,
            } => {
                let mut envelope = json!({"kind": "api", "status": status, "message": message, "details": details});
                if let Some(id) = correlation_id {
                    envelope["correlationId"] = json!(id);
                }
                envelope
            }
            CliError::Usage(message) => json!({"kind": "usage", "message": message}),
            CliError::Auth(message) => json!({"kind": "auth", "message": message}),
            CliError::Network(message) => json!({"kind": "network", "message": message}),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exit_codes_match_error_kinds() {
        let api = CliError::Api {
            status: 400,
            message: "bad".into(),
            details: vec![],
            correlation_id: None,
        };
        assert_eq!(api.exit_code(), 1);
        assert_eq!(CliError::Usage("no account".into()).exit_code(), 2);
        assert_eq!(CliError::Auth("expired".into()).exit_code(), 3);
        assert_eq!(CliError::Network("timeout".into()).exit_code(), 4);
    }

    #[test]
    fn api_error_serializes_full_envelope_with_correlation_id() {
        let error = CliError::Api {
            status: 429,
            message: "Rate limit is exceeded. Try again in 12 seconds.".into(),
            details: vec![json!({"field": "ClientGuid"})],
            correlation_id: Some("abc-123".into()),
        };
        assert_eq!(
            error.to_json(),
            json!({
                "kind": "api", "status": 429,
                "message": "Rate limit is exceeded. Try again in 12 seconds.",
                "details": [{"field": "ClientGuid"}],
                "correlationId": "abc-123",
            })
        );
    }

    #[test]
    fn auth_error_serializes_without_status() {
        assert_eq!(
            CliError::Auth("refresh expired".into()).to_json(),
            json!({"kind": "auth", "message": "refresh expired"})
        );
    }
}
