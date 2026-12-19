use thiserror::Error;

use crate::{ioctl::Ioctl, protocol_id::ProtocolId};

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum J2534Error {
    #[error("device is not open")]
    DeviceNotOpen,
    #[error("device is already in use")]
    DeviceInUse,
    #[error("invalid device id: expected {expected}, got {actual}")]
    InvalidDeviceId { expected: u32, actual: u32 },
    #[error("channel is already in use")]
    ChannelInUse,
    #[error("invalid channel id: expected {expected}, got {actual}")]
    InvalidChannelId { expected: u32, actual: u32 },
    #[error("invalid protocol id: {0:?}")]
    InvalidProtocolId(ProtocolId),
    #[error("invalid flags")]
    InvalidFlags,
    #[error("invalid baud rate")]
    InvalidBaudRate,
    #[error("invalid time interval: {0} (expected 5..=65535)")]
    InvalidTimeInterval(i32),
    #[error("invalid message id: {0}")]
    InvalidMsgId(i32),
    #[error("invalid ioctl id: {0:?}")]
    InvalidIoctlId(Ioctl),
    #[error("null or missing parameter: {0}")]
    NullParameter(&'static str),
    #[error("open failed: {0}")]
    OpenFailed(String),
    #[error("receive buffer is empty")]
    BufferEmpty,
    #[error("firmware update required: current v{current}, minimum v{required}")]
    FirmwareUpdateRequired { current: String, required: String },
    #[error("scantool operation failed: {0}")]
    Scantool(String),
    #[error("serial port error: {0}")]
    Serial(String),
    #[error("io error: {0}")]
    Io(String),
    #[error("operation failed: {0}")]
    Failed(String),
}

pub type J2534Result<T> = Result<T, J2534Error>;

/// Wire-compatible J2534 status and error codes (`OBDXJ2534.J2534Err`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum J2534Err {
    StatusNoError = 0,
    ErrNotSupported = 1,
    ErrInvalidChannelId = 2,
    ErrInvalidProtocolId = 3,
    ErrNullParameter = 4,
    ErrInvalidIoctlValue = 5,
    ErrInvalidFlags = 6,
    ErrFailed = 7,
    ErrDeviceNotConnected = 8,
    ErrTimeout = 9,
    ErrInvalidMsg = 10,
    ErrInvalidTimeInterval = 11,
    ErrExceededLimit = 12,
    ErrInvalidMsgId = 13,
    ErrDeviceInUse = 14,
    ErrInvalidIoctlId = 0xF,
    ErrBufferEmpty = 0x10,
    ErrBufferFull = 17,
    ErrBufferOverflow = 18,
    ErrPinInvalid = 19,
    ErrChannelInUse = 20,
    ErrMsgProtocolId = 21,
    ErrInvalidFilterId = 22,
    ErrNoFlowControl = 23,
    ErrNotUnique = 24,
    ErrInvalidBaudrate = 25,
    ErrInvalidConnectedDeviceId = 26,
    ErrConnectedDeviceNotOpen = 27,
    ErrNullRequired = 28,
    ErrFilterTypeNotSupported = 29,
    ErrIoctlParamIdNotSupported = 30,
    ErrVoltageInUse = 0x1F,
    ErrPinInUse = 0x20,
    ErrInitFailed = 33,
    ErrOpenFailed = 34,
    ErrBufferTooSmall = 35,
    ErrLogChanNotAllowed = 36,
    ErrSelectTypeNotSupported = 37,
    ErrConcurrentApiCall = 38,
    ErrOemVoltageTooHigh = 119,
    ErrOemVoltageTooLow = 120,
    ErrAccessViolation = 0x1000,
    ErrDllNotLoaded = 4097,
    ErrResourceInUse = 4098,
    ErrOutOfMemory = 6553,
    ErrAldlHeartbeatNotFound = 20_480,
    ErrNoResponseFromModule = 20_481,
}

impl From<&J2534Error> for J2534Err {
    fn from(err: &J2534Error) -> Self {
        match err {
            J2534Error::DeviceNotOpen => Self::ErrConnectedDeviceNotOpen,
            J2534Error::DeviceInUse => Self::ErrDeviceInUse,
            J2534Error::InvalidDeviceId { .. } => Self::ErrInvalidConnectedDeviceId,
            J2534Error::ChannelInUse => Self::ErrChannelInUse,
            J2534Error::InvalidChannelId { .. } => Self::ErrInvalidChannelId,
            J2534Error::InvalidProtocolId(_) => Self::ErrInvalidProtocolId,
            J2534Error::InvalidFlags => Self::ErrInvalidFlags,
            J2534Error::InvalidBaudRate => Self::ErrInvalidBaudrate,
            J2534Error::InvalidTimeInterval(_) => Self::ErrInvalidTimeInterval,
            J2534Error::InvalidMsgId(_) => Self::ErrInvalidMsgId,
            J2534Error::InvalidIoctlId(_) => Self::ErrInvalidIoctlId,
            J2534Error::NullParameter(_) => Self::ErrNullParameter,
            J2534Error::OpenFailed(_) => Self::ErrOpenFailed,
            J2534Error::BufferEmpty => Self::ErrBufferEmpty,
            J2534Error::FirmwareUpdateRequired { .. } => Self::ErrOpenFailed,
            J2534Error::Scantool(_)
            | J2534Error::Serial(_)
            | J2534Error::Io(_)
            | J2534Error::Failed(_) => Self::ErrFailed,
        }
    }
}

impl From<J2534Error> for J2534Err {
    fn from(err: J2534Error) -> Self {
        Self::from(&err)
    }
}
