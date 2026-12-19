#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u32)]
pub enum FilterType {
    PassFilter = 1,
    BlockFilter = 2,
    FlowControlFilter = 3,
}
