/// Hardware and firmware metadata retrieved from a connected scantool.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Details {
    pub name: String,
    pub model: String,
    pub supported_protocols: String,
    pub supported_pc_comms: String,
    pub unique_serial: String,
    pub firmware: String,
    pub hardware: String,
}
