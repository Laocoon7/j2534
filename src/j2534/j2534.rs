use std::fmt::{self, Debug};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use chrono::Utc;
use tracing::{debug, error, info, warn};

use crate::{
    error::{J2534Error, J2534Result},
    j2534::{j2534_bus::J2534Bus, j2534_state::J2534State},
    pass_thru_msg::PassThruMsg,
    pin_number::PinNumber,
};

/// Thread-safe SAE J2534-1 (`04.04`) PassThru interface wrapping an underlying [`Scantool`].
///
/// Cloning [`J2534`] is cheap and shares the same internal [`J2534State`] via an [`Arc<Mutex<_>>`].
/// If the internal mutex becomes poisoned by a panic on another thread, operations automatically
/// recover the inner state and log a warning.
#[derive(Clone, Default)]
pub struct J2534 {
    state: Arc<Mutex<J2534State>>,
}

impl Debug for J2534 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("J2534").finish_non_exhaustive()
    }
}

impl J2534 {
    /// Creates a new `J2534` instance and logs initialization metadata (PID and UTC timestamp).
    pub fn new() -> Self {
        let instance = Self::default();
        instance.initialize();
        instance
    }

    fn initialize(&self) {
        info!(
            pid = std::process::id(),
            timestamp = %Utc::now(),
            "J2534 library initialized"
        );
    }

    fn lock_state(&self) -> std::sync::MutexGuard<'_, J2534State> {
        self.state.lock().unwrap_or_else(|poisoned| {
            warn!("J2534 mutex was poisoned; recovering");
            poisoned.into_inner()
        })
    }

    fn record_and_return<T>(&self, res: J2534Result<T>, context: &str) -> J2534Result<T> {
        if let Err(ref e) = res {
            error!(context, error = %e, "J2534 operation failed");
            let mut guard = self.lock_state();
            guard.last_error = Some(format!("{context}: {e}"));
        }
        res
    }

    /// Closes an open PassThru device connection and resets all session state to defaults.
    ///
    /// # Errors
    /// * [`J2534Error::InvalidDeviceId`] if `device_id` does not match the active device.
    /// * [`J2534Error::DeviceNotOpen`] if no tool is currently connected (attempts port disconnect first).
    pub fn pass_thru_close(&self, device_id: u32) -> J2534Result<()> {
        info!(device_id, "PassThruClose called");
        let res = (|| -> J2534Result<()> {
            let mut guard = self.lock_state();
            if guard.device_id != device_id {
                return Err(J2534Error::InvalidDeviceId {
                    expected: guard.device_id,
                    actual: device_id,
                });
            }
            if !guard.is_tool_connected {
                guard.tool.disconnect_port();
                return Err(J2534Error::DeviceNotOpen);
            }
            guard.reset_to_defaults();
            Ok(())
        })();
        self.record_and_return(res, "PassThruClose")
    }

    /// Reads up to `max_msgs` incoming vehicle network messages from the specified channel.
    ///
    /// Drains messages first from the local `network_queue` and then from [`J2534Bus::global()`].
    /// * When `timeout_ms == 0`, performs a non-blocking poll (with a 50 ms deadline guard) and
    ///   returns immediately as soon as at least one message is retrieved.
    /// * When `timeout_ms > 0`, polls in 10 ms intervals until at least one message arrives or
    ///   the timeout expires.
    ///
    /// # Errors
    /// * [`J2534Error::DeviceNotOpen`] or [`J2534Error::InvalidChannelId`] if the channel is invalid.
    /// * [`J2534Error::BufferEmpty`] if no messages arrive before `timeout_ms` elapses.
    pub fn pass_thru_read_msgs(
        &self,
        channel_id: u32,
        max_msgs: usize,
        timeout_ms: u32,
    ) -> J2534Result<Vec<PassThruMsg>> {
        debug!(channel_id, max_msgs, timeout_ms, "PassThruReadMsgs called");
        let effective_timeout = Duration::from_millis(if timeout_ms == 0 {
            50
        } else {
            timeout_ms as u64
        });
        let deadline = Instant::now() + effective_timeout;

        let mut out = Vec::new();
        loop {
            {
                let mut guard = self.lock_state();
                guard.ensure_channel_open(channel_id)?;

                while out.len() < max_msgs {
                    if let Some(msg) = guard
                        .network_queue
                        .pop_front()
                        .or_else(|| J2534Bus::global().pop_network_msg())
                    {
                        out.push(msg);
                        if timeout_ms == 0 {
                            return Ok(out);
                        }
                    } else {
                        break;
                    }
                }

                if !out.is_empty() {
                    return Ok(out);
                }

                if Instant::now() >= deadline {
                    return Err(J2534Error::BufferEmpty);
                }
            }

            thread::sleep(Duration::from_millis(10));
        }
    }

    /// Asynchronous variant of [`J2534::pass_thru_read_msgs`] using [`smol::Timer`] between polls.
    ///
    /// Avoids blocking executor worker threads while waiting for incoming bus frames.
    pub async fn pass_thru_read_msgs_async(
        &self,
        channel_id: u32,
        max_msgs: usize,
        timeout_ms: u32,
    ) -> J2534Result<Vec<PassThruMsg>> {
        let effective_timeout = Duration::from_millis(if timeout_ms == 0 {
            50
        } else {
            timeout_ms as u64
        });
        let deadline = Instant::now() + effective_timeout;

        let mut out = Vec::new();
        loop {
            {
                let mut guard = self.lock_state();
                guard.ensure_channel_open(channel_id)?;

                while out.len() < max_msgs {
                    if let Some(msg) = guard
                        .network_queue
                        .pop_front()
                        .or_else(|| J2534Bus::global().pop_network_msg())
                    {
                        out.push(msg);
                        if timeout_ms == 0 {
                            return Ok(out);
                        }
                    } else {
                        break;
                    }
                }

                if !out.is_empty() {
                    return Ok(out);
                }

                if Instant::now() >= deadline {
                    return Err(J2534Error::BufferEmpty);
                }
            }

            smol::Timer::after(Duration::from_millis(10)).await;
        }
    }

    /// Sets programming voltage (`voltage_mv`) on the specified DLC [`PinNumber`].
    ///
    /// **Note:** Currently implemented as a logged no-op for GT hardware compatibility.
    pub fn pass_thru_set_programming_voltage(
        &self,
        device_id: u32,
        pin: PinNumber,
        voltage_mv: u32,
    ) -> J2534Result<()> {
        info!(
            device_id,
            ?pin,
            voltage_mv,
            "PassThruSetProgrammingVoltage (no-op on GT)"
        );
        Ok(())
    }

    /// Reads version strings for an open PassThru device.
    ///
    /// # Returns
    /// A tuple of `(firmware_version, dll_version, api_version)`:
    /// * `firmware_version`: Reported hardware firmware (defaults to `"01.00"` if empty).
    /// * `dll_version`: Crate version from `CARGO_PKG_VERSION`.
    /// * `api_version`: Fixed SAE J2534 API revision (`"04.04"`).
    pub fn pass_thru_read_version(&self, device_id: u32) -> J2534Result<(String, String, String)> {
        let guard = self.lock_state();
        guard.ensure_device_open(device_id)?;
        let firmware = if guard.tool.details.firmware.is_empty() {
            "01.00".to_string()
        } else {
            guard.tool.details.firmware.clone()
        };
        let dll_version = env!("CARGO_PKG_VERSION").to_string();
        let api_version = "04.04".to_string();
        Ok((firmware, dll_version, api_version))
    }

    /// Returns a human-readable description of the most recent J2534 error, or `"No error recorded"`.
    pub fn pass_thru_get_last_error(&self) -> String {
        let guard = self.lock_state();
        guard
            .last_error
            .clone()
            .unwrap_or_else(|| "No error recorded".to_string())
    }
}
