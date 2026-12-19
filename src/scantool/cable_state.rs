/// Operating mode of the connected diagnostic cable.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u32)]
pub enum CableState {
    Dvi = 0,
    Elm = 1,
    Failed = 2,
}
