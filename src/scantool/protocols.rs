/// Supported vehicle bus protocols on the scantool hardware.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u32)]
pub enum Protocols {
    /// GM Assembly Line Diagnostic Link (8192 / 160 baud).
    Aldl = 0,
    /// SAE J1850 Variable Pulse Width (10.4 / 41.6 kbps).
    Vpw = 1,
    /// High-Speed CAN (ISO 15765 / 500 kbps).
    Hscan = 2,
    /// GM Single-Wire CAN (GMLAN / 33.3 kbps).
    Gmlan = 3,
    /// Medium-Speed CAN (125 kbps).
    Mscan = 4,
    /// No active vehicle protocol selected.
    NotConnected = 0xFF,
}

impl Protocols {
    pub const fn from_u8(val: u8) -> Self {
        match val {
            0 => Self::Aldl,
            1 => Self::Vpw,
            2 => Self::Hscan,
            3 => Self::Gmlan,
            4 => Self::Mscan,
            _ => Self::NotConnected,
        }
    }
}
