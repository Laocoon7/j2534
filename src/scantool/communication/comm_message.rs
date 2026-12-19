use std::fmt::Display;

use crate::scantool::communication::ErrResponse;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommMessage {
    pub message: Vec<u8>,
    pub timestamp: u64,
    pub error: ErrResponse,
}

impl CommMessage {
    pub fn new(message: Vec<u8>, timestamp: u64, error: ErrResponse) -> Self {
        Self {
            message,
            timestamp,
            error,
        }
    }

    pub fn get_bytes(&self) -> &[u8] {
        &self.message
    }
}

impl Display for CommMessage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let parts: Vec<String> = self.message.iter().map(|b| format!("{b:02X}")).collect();
        write!(f, "{}", parts.join(" "))
    }
}
