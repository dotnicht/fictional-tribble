use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("not found: {0}")]
    NotFound(String),
    #[error("database error: {0}")]
    Database(String),
    #[error("scan error: {0}")]
    Scan(String),
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
}
