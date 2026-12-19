#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CanFilter {
    pub id: i64,
    pub is_extended: u8,
    pub rtr: u8,
    pub mask: i64,
    pub flow: i64,
    pub filter_type: u8,
    pub enabled: u8,
}
