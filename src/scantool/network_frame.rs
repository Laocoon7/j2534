/// Decoded vehicle network frame containing arbitration ID, payload bytes, and CAN flags.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NetworkFrame {
    pub id: i64,
    pub data: Vec<u8>,
    pub rtr: u8,
    pub is_extended: u8,
}
