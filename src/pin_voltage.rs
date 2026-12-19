#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u32)]
pub enum PinVoltage {
    FepsVoltage = 18_000,
    ShortToGround = 4_294_967_294,
    VoltageOff = u32::MAX,
}
