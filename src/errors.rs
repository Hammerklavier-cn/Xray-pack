use std::path::PathBuf;

pub type PackResult<T> = Result<T, PackError>;

#[derive(Debug, thiserror::Error)]
pub enum PackError {
    #[error("I/O error: {0}")]
    IoError(#[from] std::io::Error),

    #[error("Failed to build Xray-core: {0}")]
    BuildFailed(String),

    #[error("Checksum failed. Expected {expected}, got {got}")]
    ChecksumFailed { expected: String, got: String },

    #[error("Invalid checksum file: {0}")]
    InvalidChecksum(String),

    #[error("Failed to copy from {0} to {1}")]
    CopyFailed(PathBuf, PathBuf),

    #[error("Failed to create file or directory at {0}")]
    CreateFailed(PathBuf),

    #[error("Failed to delete file or directory at {0}")]
    DeleteFailed(PathBuf),

    #[error("Git operation failed: {0}")]
    GitError(#[from] git2::Error),

    #[error("{0} required but not found.")]
    MissingDependency(String),

    #[error("Network error: {0}")]
    NetworkError(#[from] reqwest::Error),

    #[error("Incomplete download from {url}: expected {expected} bytes, got {got}")]
    IncompleteDownload {
        url: String,
        expected: u64,
        got: u64,
    },

    #[error("Unsupported platform: {0}")]
    UnsupportedPlatform(String),

    #[error("Failed to read file at {0}")]
    ReadFailed(PathBuf),

    #[error("Zip error: {0}")]
    ZipError(#[from] zip::result::ZipError),
}
