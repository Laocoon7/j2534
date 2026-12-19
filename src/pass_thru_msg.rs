use crate::{
    error::{PassThruMsgError, PassThruMsgResult},
    protocol_id::ProtocolId,
    rx_status::RxStatus,
    tx_flag::TxFlag,
};

/// Maximum payload size of a J2534 `PassThruMsg`.
pub const PASS_THRU_MSG_DATA_MAX: usize = 4128;

/// Rust equivalent of C#'s `PassThruMsg`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct PassThruMsg {
    pub protocol_id: ProtocolId,
    pub rx_status: RxStatus,
    pub tx_flags: TxFlag,
    pub timestamp: u32,
    pub data_size: u32,
    pub extra_data_index: u32,
    pub data: [u8; PASS_THRU_MSG_DATA_MAX],
}

impl Default for PassThruMsg {
    fn default() -> Self {
        Self {
            protocol_id: ProtocolId::Can,
            rx_status: RxStatus::NONE,
            tx_flags: TxFlag::NONE,
            timestamp: 0,
            data_size: 0,
            extra_data_index: 0,
            data: [0u8; PASS_THRU_MSG_DATA_MAX],
        }
    }
}

impl PassThruMsg {
    pub fn new(protocol_id: ProtocolId, tx_flags: TxFlag, bytes: &[u8]) -> PassThruMsgResult<Self> {
        let mut msg = Self {
            protocol_id,
            tx_flags,
            ..Self::default()
        };
        msg.set_bytes(bytes)?;
        Ok(msg)
    }

    pub fn with_rx_status(
        protocol_id: ProtocolId,
        tx_flags: TxFlag,
        rx_status: RxStatus,
        bytes: &[u8],
    ) -> PassThruMsgResult<Self> {
        let mut msg = Self {
            protocol_id,
            tx_flags,
            rx_status,
            ..Self::default()
        };
        msg.set_bytes(bytes)?;
        Ok(msg)
    }

    pub fn with_timestamp(
        protocol_id: ProtocolId,
        tx_flags: TxFlag,
        rx_status: RxStatus,
        timestamp_micros: u32,
        bytes: &[u8],
    ) -> PassThruMsgResult<Self> {
        let mut msg = Self {
            protocol_id,
            tx_flags,
            rx_status,
            timestamp: timestamp_micros,
            extra_data_index: bytes.len() as u32,
            ..Self::default()
        };
        msg.set_bytes(bytes)?;
        Ok(msg)
    }

    pub fn set_bytes(&mut self, bytes: &[u8]) -> PassThruMsgResult<()> {
        if bytes.len() > PASS_THRU_MSG_DATA_MAX {
            return Err(PassThruMsgError::MessageTooLarge {
                actual: bytes.len(),
                max: PASS_THRU_MSG_DATA_MAX,
            });
        }
        self.data_size = bytes.len() as u32;
        self.data[..bytes.len()].copy_from_slice(bytes);
        Ok(())
    }

    pub fn get_bytes(&self) -> &[u8] {
        let len = (self.data_size as usize).min(PASS_THRU_MSG_DATA_MAX);
        &self.data[..len]
    }

    pub fn to_string_indented(&self, tab: &str) -> String {
        let hex: Vec<String> = self
            .get_bytes()
            .iter()
            .map(|b| format!("{b:02X}"))
            .collect();
        format!(
            "\n{tab}Protocol: {:?}\n{tab}RxStatus: {:?}\n{tab}Timestamp: {}\n{tab}ExtraDataIndex: {}\n{tab}Data: {}",
            self.protocol_id,
            self.rx_status,
            self.timestamp,
            self.extra_data_index,
            hex.join("-")
        )
    }
}
