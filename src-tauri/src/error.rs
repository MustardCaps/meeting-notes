use serde::{Serialize, Serializer};
use std::fmt;

/// Error type returned from every Tauri command. Serializes as a plain string for the frontend.
#[derive(Debug)]
pub enum AppError {
    Database(sqlx::Error),
    Migration(sqlx::migrate::MigrateError),
    Io(std::io::Error),
    Network(String),
    NotFound(String),
    Invalid(String),
    /// Claude Code or Copilot CLI failed. The message is shown as is, with no prefix.
    Ai(String),
    /// The AI provider is out of tokens, rate limited, or out of quota. The frontend reads the
    /// id in brackets to offer switching to the other provider.
    OutOfTokens {
        id: &'static str,
        name: &'static str,
    },
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AppError::Database(e) => write!(f, "database error: {e}"),
            AppError::Migration(e) => write!(f, "migration error: {e}"),
            AppError::Io(e) => write!(f, "file error: {e}"),
            AppError::Network(e) => write!(f, "network error: {e}"),
            AppError::NotFound(what) => write!(f, "not found: {what}"),
            AppError::Invalid(why) => write!(f, "invalid input: {why}"),
            AppError::Ai(message) => write!(f, "{message}"),
            AppError::OutOfTokens { id, name } => write!(
                f,
                "out of tokens ({id}): {name} is out of tokens or hit its usage limit."
            ),
        }
    }
}

impl std::error::Error for AppError {}

impl From<sqlx::Error> for AppError {
    fn from(e: sqlx::Error) -> Self {
        AppError::Database(e)
    }
}

impl From<sqlx::migrate::MigrateError> for AppError {
    fn from(e: sqlx::migrate::MigrateError) -> Self {
        AppError::Migration(e)
    }
}

impl From<std::io::Error> for AppError {
    fn from(e: std::io::Error) -> Self {
        AppError::Io(e)
    }
}

impl Serialize for AppError {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_string())
    }
}
