#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct VpwRangeFilter {
    pub start: u8,
    pub finish: u8,
    pub enabled: u8,
}
