// src/error.rs

use thiserror::Error;

/// Top-level error type for the entire application
#[derive(Error, Debug)]
pub enum AppError {
    #[error("Configuration error: {0}")]
    Config(#[from] #[source] ConfigError),

    #[error("CSV parsing error: {0}")]
    Parse(#[from] #[source] ParseError),

    #[error("Car ratings error: {0}")]
    CarRatings(#[from] #[source] CarRatingError),

    #[error("Server error: {0}")]
    Server(#[from] #[source] ServerError),

    #[error("File watcher error: {0}")]
    Watcher(#[from] #[source] WatcherError),

    #[error("IO error: {0}")]
    Io(#[from] #[source] std::io::Error),

    #[error("JSON serialization error: {0}")]
    Json(#[from] #[source] serde_json::Error),

    #[error("Missing required argument: {0}")]
    MissingArgument(String),

    #[error("Invalid value: {0}")]
    InvalidValue(String),
}

/// File watching errors
#[derive(Error, Debug)]
pub enum WatcherError {
    #[error("Failed to initialize file watcher: {0}")]
    InitError(#[source] #[from] std::io::Error),

    #[error("Failed to watch file path '{path}': {source}")]
    WatchError {
        path: String,
        #[source]
        source: notify::Error,
    },

    #[error("Debouncer error: {0}")]
    DebounceError(#[source] #[from] notify::Error),

    #[error("Internal watcher task panicked: {0}")]
    Panic(String),
}


/// Configuration-related errors
#[derive(Error, Debug)]
pub enum ConfigError {
    #[error("Failed to load configuration file: {0}")]
    FileLoad(#[from] #[source] config::ConfigError),

    #[error("Configuration deserialization failed: {0}")]
    Deserialization(#[source] config::ConfigError),

    #[error("Invalid environment: {0}")]
    InvalidEnvironment(String),
}

/// CSV parsing errors
#[derive(Error, Debug)]
pub enum ParseError {
    #[error("IO error while reading CSV: {0}")]
    Io(#[from] #[source] std::io::Error),

    #[error("CSV format error: {0}")]
    Csv(#[from] #[source] csv::Error),

    #[error("Invalid time format: {0}")]
    InvalidTime(String),

    #[error("Invalid position value: {0}")]
    InvalidPosition(String),
}

/// Car ratings loading errors
#[derive(Error, Debug)]
pub enum CarRatingError {
    #[error("IO error while loading ratings: {0}")]
    Io(#[from] #[source] std::io::Error),

    #[error("Invalid car rating line at {0}: {1}")]
    ParseError(usize, String),

    #[error("Car not found in ratings: {0}")]
    CarNotFound(String),
}

/// Server-related errors
#[derive(Error, Debug)]
pub enum ServerError {
    #[error("Failed to bind to address: {0}")]
    BindError(#[source] std::io::Error),

    #[error("Server runtime error: {0}")]
    RuntimeError(#[source] std::io::Error),

    #[error("Request handling error: {0}")]
    RequestError(String),
}