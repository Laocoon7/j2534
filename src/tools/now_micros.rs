use std::time::{SystemTime, UNIX_EPOCH};

/// Returns monotonic-ish microsecond timestamp for `PassThruMsg`.
#[inline]
pub fn now_micros() -> u32 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_micros() as u32)
        .unwrap_or(0)
}
