#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u32)]
pub enum PinNumber {
    Aux = 0,
    Pin1 = 1,
    Pin3 = 3,
    Pin6 = 6,
    Pin9 = 9,
    Pin11 = 11,
    Pin12 = 12,
    Pin13 = 13,
    Pin14 = 14,
    Pin15 = 0xF,
}
