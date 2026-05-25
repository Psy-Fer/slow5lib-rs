use thiserror::Error;

#[derive(Debug, Error)]
pub enum SlowError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("invalid format: {0}")]
    InvalidFormat(String),

    #[error("decompression failed: {0}")]
    Decompression(String),

    #[error("read id not found: {0}")]
    NotFound(String),

    #[error("index error: {0}")]
    Index(String),
}

pub type Result<T> = std::result::Result<T, SlowError>;
