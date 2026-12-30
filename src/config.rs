use crate::error::{MbcError, Result};

#[derive(Clone)]
pub struct Config {
    pub base_url: String,
    pub timeout_seconds: u64,
    pub api_key: Option<String>,
    pub api_secret: Option<String>,
}

impl std::fmt::Debug for Config {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Config")
            .field("base_url", &self.base_url)
            .field("timeout_seconds", &self.timeout_seconds)
            .field("has_api_key", &self.api_key.is_some())
            .field("has_api_secret", &self.api_secret.is_some())
            .finish()
    }
}

impl Config {
    pub fn from_env() -> Self {
        let base_url = std::env::var("MBC_BASE_URL")
            .unwrap_or_else(|_| "https://api.mercadobitcoin.net/api/v4".to_string());

        let timeout_seconds = std::env::var("MBC_TIMEOUT")
            .unwrap_or_else(|_| "30".to_string())
            .parse()
            .unwrap_or(30);

        let api_key = std::env::var("MBC_API_KEY").ok();
        let api_secret = std::env::var("MBC_API_SECRET").ok();

        Config {
            base_url,
            timeout_seconds,
            api_key,
            api_secret,
        }
    }

    pub fn validate(&self) -> Result<()> {
        if self.base_url.is_empty() {
            return Err(MbcError::ConfigError(
                "base_url não pode estar vazio".to_string(),
            ));
        }

        if self.timeout_seconds == 0 {
            return Err(MbcError::ConfigError(
                "timeout_seconds deve ser maior que 0".to_string(),
            ));
        }

        match (&self.api_key, &self.api_secret) {
            (None, None) => Ok(()),
            (Some(api_key), Some(api_secret))
                if !api_key.is_empty() && !api_secret.is_empty() =>
            {
                Ok(())
            }
            _ => Err(MbcError::ConfigError(
                "MBC_API_KEY and MBC_API_SECRET must both be set and non-empty".to_string(),
            )),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Config;

    fn config(api_key: Option<&str>, api_secret: Option<&str>) -> Config {
        Config {
            base_url: "https://api.mercadobitcoin.net/api/v4".to_string(),
            timeout_seconds: 30,
            api_key: api_key.map(str::to_string),
            api_secret: api_secret.map(str::to_string),
        }
    }

    #[test]
    fn credentials_are_optional_for_public_endpoints() {
        assert!(config(None, None).validate().is_ok());
    }

    #[test]
    fn credentials_must_be_configured_together() {
        assert!(config(Some("client-id"), None).validate().is_err());
        assert!(config(None, Some("client-secret")).validate().is_err());
        assert!(config(Some(""), Some("client-secret")).validate().is_err());
    }

    #[test]
    fn debug_output_redacts_credentials() {
        let debug = format!("{:?}", config(Some("client-id"), Some("client-secret")));

        assert!(!debug.contains("client-id"));
        assert!(!debug.contains("client-secret"));
    }
}
