#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u64)]
pub enum ErrResponse {
    Success = 0,
    Timeout = 1,
    IncorrectChksm = 2,
    Unknown = 0xF,
}
