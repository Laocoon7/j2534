/// Connection outcome returned by [`Scantool::connect_port`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u32)]
pub enum PortStatus {
    Failed = 0,
    Ok = 1,
    UsedByAnotherApplication = 2,
}
