use thiserror::Error;

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum PassThruMsgError {
    #[error("data length {actual} exceeds PassThruMsg capacity {max}")]
    MessageTooLarge { actual: usize, max: usize },
}

pub type PassThruMsgResult<T> = std::result::Result<T, PassThruMsgError>;
