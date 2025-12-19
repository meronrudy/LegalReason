use thiserror::Error;

#[derive(Debug, Error)]
pub enum SettlementError {
    #[error("validation error: {0}")]
    Validation(String),
    #[error("internal error: {0}")]
    Internal(String),
}

pub type SettlementResult<T> = Result<T, SettlementError>;
