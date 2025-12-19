use thiserror::Error;

#[derive(Debug, Error)]
pub enum EngineError {
    #[error("validation error: {0}")]
    Validation(String),

    #[error("unsupported: {0}")]
    Unsupported(String),

    #[error("internal error: {0}")]
    Internal(String),
    
    #[error("license invalid: {0}")]
    LicenseInvalid(String),
    
    #[error("graph state error: {0}")]
    GraphState(String),
}

pub type EngineResult<T> = Result<T, EngineError>;
