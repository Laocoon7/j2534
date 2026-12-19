#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ObdxDevice {
    pub name: String,
    pub unique_id_string: String,
    pub unique_id_int: u64,
}
