use crate::{filter_type::FilterType, pass_thru_msg::PassThruMsg};

/// Represents an active J2534 message filter (`PASS_FILTER`, `BLOCK_FILTER`, or `FLOW_CONTROL_FILTER`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct FilterEntry {
    id: u32,
    mask: PassThruMsg,
    pattern: PassThruMsg,
    flow: Option<PassThruMsg>,
    filter_type: FilterType,
}
