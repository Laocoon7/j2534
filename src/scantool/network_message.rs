use std::fmt::Display;

use chrono::prelude::{DateTime, Utc};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NetworkMessage {
    pub id: u32,
    pub raw_msg: Vec<u8>,
    pub timestamp: DateTime<Utc>,
}

impl NetworkMessage {
    pub fn new(id: u32, raw_msg: Vec<u8>, timestamp: DateTime<Utc>) -> Self {
        Self {
            id,
            raw_msg,
            timestamp,
        }
    }

    pub fn get_bytes(&self) -> &[u8] {
        &self.raw_msg
    }
}

impl Display for NetworkMessage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let parts: Vec<String> = self.raw_msg.iter().map(|b| format!("{b:02X}")).collect();
        write!(f, "{}", parts.join(" "))
    }
}
