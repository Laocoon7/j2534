use std::collections::VecDeque;
use std::sync::{Condvar, Mutex, OnceLock};
use std::time::Duration;

use crate::{pass_thru_msg::PassThruMsg, protocol_id::ProtocolId};

/// Process-wide singleton message bus decoupling serial background I/O from the J2534 API layer.
///
/// The background serial reader pushes decoded vehicle frames onto [`J2534Bus::global()`] and wakes
/// threads waiting on command acknowledgments via a condition variable.
pub struct J2534Bus {
    pub connected_protocol: Mutex<ProtocolId>,
    network_queue: Mutex<VecDeque<PassThruMsg>>,
    cmd_lock: Mutex<()>,
    cmd_notify: Condvar,
}

impl J2534Bus {
    /// Returns a reference to the lazily initialized global [`J2534Bus`] singleton.
    pub fn global() -> &'static Self {
        static INSTANCE: OnceLock<J2534Bus> = OnceLock::new();
        INSTANCE.get_or_init(|| Self {
            connected_protocol: Mutex::new(ProtocolId::Can),
            network_queue: Mutex::new(VecDeque::new()),
            cmd_lock: Mutex::new(()),
            cmd_notify: Condvar::new(),
        })
    }

    /// Appends a decoded [`PassThruMsg`] to the global incoming network queue.
    pub fn enqueue_network_msg(&self, msg: PassThruMsg) {
        if let Ok(mut q) = self.network_queue.lock() {
            q.push_back(msg);
        }
    }

    /// Discards all pending messages in the global incoming network queue.
    pub fn clear_network_queue(&self) {
        if let Ok(mut q) = self.network_queue.lock() {
            q.clear();
        }
    }

    /// Pops the oldest [`PassThruMsg`] from the global network queue, if available.
    pub fn pop_network_msg(&self) -> Option<PassThruMsg> {
        self.network_queue
            .lock()
            .ok()
            .and_then(|mut q| q.pop_front())
    }

    /// Blocks the calling thread until a command response frame arrives or `timeout` elapses.
    pub fn wait_command_frame(&self, timeout: Duration) {
        if let Ok(g) = self.cmd_lock.lock() {
            let _ = self.cmd_notify.wait_timeout(g, timeout);
        }
    }

    /// Wakes all threads waiting in [`J2534Bus::wait_command_frame`].
    pub fn signal_command_frame(&self) {
        self.cmd_notify.notify_all();
    }
}
