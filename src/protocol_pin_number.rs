#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u32)]
pub enum ProtocolPinNumber {
    Aldl = 2304,
    Vpw = 0x200,
    HsCan = 1550,
    MsCan = 779,
    GmLan = 0x100,
}
