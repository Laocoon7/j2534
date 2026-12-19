#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AldlFilter {
    pub num: u8,
    pub id: u8,
    pub mask: u8,
    pub filter_type: u8,
    pub enabled: u8,
}
