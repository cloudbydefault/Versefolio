use serde::Serialize;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("{0}")]
    Message(String),
    #[error(transparent)]
    Sqlite(#[from] rusqlite::Error),
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    SerdeJson(#[from] serde_json::Error),
}

impl AppError {
    pub fn msg(s: impl Into<String>) -> Self {
        Self::Message(s.into())
    }

    /// Human-readable SQLite primary / extended codes (BUSY vs LOCKED distinction).
    pub fn describe_sqlite_if(err: &AppError) -> String {
        match err {
            AppError::Sqlite(e) => Self::describe_sqlite(e),
            _ => err.to_string(),
        }
    }

    pub fn describe_sqlite(err: &rusqlite::Error) -> String {
        match err {
            rusqlite::Error::SqliteFailure(fe, Some(msg)) => {
                let primary = fe.code as i32;
                let extended = fe.extended_code as i32;
                let kind = match primary {
                    5 => "SQLITE_BUSY (another connection holds a conflicting lock)",
                    6 => "SQLITE_LOCKED (lock within this connection, e.g. open statement vs new write)",
                    _ => "SQLite",
                };
                format!("{kind}: {msg} (primary={primary}, extended={extended})")
            }
            rusqlite::Error::SqliteFailure(fe, None) => {
                format!(
                    "SQLite failure primary={} extended={}",
                    fe.code as i32,
                    fe.extended_code as i32
                )
            }
            other => other.to_string(),
        }
    }
}

#[derive(Serialize)]
pub struct ErrorPayload {
    pub message: String,
}

impl From<AppError> for String {
    fn from(value: AppError) -> Self {
        value.to_string()
    }
}

pub type AppResult<T> = Result<T, AppError>;