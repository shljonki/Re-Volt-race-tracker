// src/config.rs

use config::{Config, File, Environment as ConfigEnv};
use serde::{Deserialize, Serialize};
use std::env;
use crate::error::{ConfigError};
use tracing::warn;

/// Represents the deployment environment.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Environment {
    Local,
    Production,
}

impl TryFrom<String> for Environment {
    type Error = String;

    fn try_from(s: String) -> Result<Self, Self::Error> {
        match s.to_lowercase().as_str() {
            "local" => Ok(Environment::Local),
            "production" => Ok(Environment::Production),
            _ => Err(format!("Unknown environment: {}. Use 'local' or 'production'.", s)),
        }
    }
}

impl Environment {
    pub fn as_str(&self) -> &'static str {
        match self {
            Environment::Local => "local",
            Environment::Production => "production",
        }
    }
}

/// Root configuration structure.
#[derive(Debug, Clone, Deserialize)]
pub struct Settings {
    pub application: ApplicationSettings,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ApplicationSettings {
    pub host: String,
    pub port: u16,
    pub require_ssl: bool,
    pub csv_path: String,
    pub ratings_path: String,
}

/// Loads configuration from files and environment variables.
pub fn get_configuration() -> Result<Settings, ConfigError> {
    let base_path = std::env::current_dir().expect("Failed to get current directory");
    let config_dir = base_path.join("configuration");

    let environment: Environment = env::var("APP_ENV")
        .unwrap_or_else(|_| "local".into())
        .try_into()
        .map_err(ConfigError::InvalidEnvironment)?;

    if environment == Environment::Production {
        warn!("Running in PRODUCTION mode. Host is bound to 0.0.0.0. Ensure firewall rules are set!");
    }

    let env_filename = format!("{}.yaml", environment.as_str());
    let base_filename = "base.yaml";

    let config_builder = Config::builder()
        .add_source(File::from(config_dir.join(base_filename)).required(false))
        .add_source(File::from(config_dir.join(&env_filename)).required(false))
        .add_source(
            ConfigEnv::with_prefix("APP")
                .prefix_separator("_")
                .separator("__")
        );

    let settings = config_builder.build().map_err(ConfigError::FileLoad)?;
    settings.try_deserialize().map_err(ConfigError::Deserialization)
}