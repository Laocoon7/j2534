#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct SParam {
    pub parameter: u32,
    pub value: u32,
    pub supported: u32,
}
