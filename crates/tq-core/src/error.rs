use thiserror::Error;

#[derive(Debug, Error)]
pub enum TqError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),

    #[error("Titan Quest is currently running ({0}). Close the game before modifying save files.")]
    GameIsRunning(String),

    #[error("Save file changed on disk since it was loaded ({0}). Refresh and try again.")]
    SourceModifiedExternally(String),

    #[error("Invalid archive format: {0}")]
    InvalidArchive(String),

    #[error("Invalid save file format: {0}")]
    InvalidSave(String),

    #[error("Not found: {0}")]
    NotFound(String),

    #[error("Validation error: {0}")]
    Validation(String),

    #[error("Asset decode error: {0}")]
    AssetDecode(String),
}

pub type TqResult<T> = Result<T, TqError>;
