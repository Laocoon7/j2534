use thiserror::Error;

use crate::error::J2534Error;

/// Library error type replacing C#'s `Scantool.Errors` and `ResponseType<T>`.
#[derive(Debug, Error)]
pub enum ScantoolError {
    #[error("unknown scantool error")]
    Unknown,
    #[error("no COM ports available")]
    NoComportsAvailable,
    #[error("no COM port selected")]
    NoComportSelected,
    #[error("failed to connect to COM port: {0}")]
    FailedConnectToComport(String),
    #[error("failed to switch to DVI mode")]
    FailedSwitchDvi,
    #[error("failed to get cable details")]
    FailedGettingCableDetails,
    #[error("unknown cable detected")]
    UnknownCableDetected,
    #[error("tool disconnected")]
    ToolDisconnected,
    #[error("no response timeout")]
    NoResponseTimeout,
    #[error("partial response received")]
    PartialResponse,
    #[error("failed tool command request")]
    FailedToolCommandRequest,
    #[error("failed writing to network")]
    FailedWritingToNetwork,
    #[error("scantool timeout")]
    ScantoolTimeout,
    #[error("scantool checksum error (expected {expected:#04X}, got {actual:#04X})")]
    ChecksumError { expected: u8, actual: u8 },
    #[error("scantool negative response (0x7F)")]
    NegativeResponse7F,
    #[error("invalid ECU response")]
    InvalidEcuResponse,
    #[error("port is in use by another application")]
    PortUsedByAnotherApplication,
    #[error("serialport error: {0}")]
    Serial(#[from] serialport::Error),
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("response frame too short (expected index {index}, len {len})")]
    ResponseTooShort { index: usize, len: usize },
    #[error("lock poisoned")]
    LockPoisoned,
    #[error("generic failure: {0}")]
    Generic(String),
}

pub type ScantoolResult<T> = Result<T, ScantoolError>;

impl From<ScantoolError> for J2534Error {
    fn from(err: ScantoolError) -> Self {
        Self::Scantool(err.to_string())
    }
}
