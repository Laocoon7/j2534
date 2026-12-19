use std::io::{Read, Write};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};
use std::{collections::VecDeque, fmt::Debug};

use tracing::{debug, error, info, trace, warn};

use crate::{
    error::{ScantoolError, ScantoolResult},
    j2534::J2534Bus,
    pass_thru_msg::PassThruMsg,
    protocol_id::ProtocolId,
    rx_status::RxStatus,
    scantool::{Protocols, communication::PortState},
    tools::now_micros,
    tx_flag::TxFlag,
};

/// Low-level serial port manager and background DVI frame demultiplexer.
///
/// Spawns a dedicated `"scantool-serial-rx"` thread on [`Communication::open`] that continuously
/// reads bytes from the OS serial port. While `is_in_dvi_mode` is `true`, incoming bytes are
/// framed, checksum-verified, and split into:
/// * **Network traffic (`0x07`, `0x08`, `0x09`):** Routed directly to [`J2534Bus::global()`].
/// * **Command responses:** Pushed onto `PortState::frames` and signaled via [`J2534Bus::signal_command_frame`].
pub struct Communication {
    pub is_in_dvi_mode: Arc<AtomicBool>,
    pub baud_rate: Mutex<u32>,
    pub write_buffer_size: Mutex<u32>,
    pub read_buffer_size: Mutex<u32>,
    pub port_name: Mutex<String>,

    state: Arc<Mutex<PortState>>,
    notify: Arc<Condvar>,
    exit_flag: Arc<AtomicBool>,
    reader_running: Arc<AtomicBool>,
    reader_thread: Mutex<Option<JoinHandle<()>>>,
    current_protocol: Arc<Mutex<Protocols>>,
}

impl Debug for Communication {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Communication")
            .field(
                "is_in_dvi_mode",
                &self.is_in_dvi_mode.load(Ordering::Relaxed),
            )
            .field("is_open", &self.is_open())
            .finish_non_exhaustive()
    }
}

impl Default for Communication {
    fn default() -> Self {
        Self::new()
    }
}

impl Communication {
    pub fn new() -> Self {
        Self {
            is_in_dvi_mode: Arc::new(AtomicBool::new(false)),
            baud_rate: Mutex::new(921_600),
            write_buffer_size: Mutex::new(32_768),
            read_buffer_size: Mutex::new(32_768),
            port_name: Mutex::new(String::new()),
            state: Arc::new(Mutex::new(PortState {
                port: None,
                rx_buf: VecDeque::with_capacity(65_536),
                frames: VecDeque::new(),
            })),
            notify: Arc::new(Condvar::new()),
            exit_flag: Arc::new(AtomicBool::new(false)),
            reader_running: Arc::new(AtomicBool::new(false)),
            reader_thread: Mutex::new(None),
            current_protocol: Arc::new(Mutex::new(Protocols::Vpw)),
        }
    }

    pub fn is_open(&self) -> bool {
        self.state.lock().map(|s| s.port.is_some()).unwrap_or(false)
    }

    pub fn set_current_protocol(&self, proto: Protocols) {
        if let Ok(mut p) = self.current_protocol.lock() {
            *p = proto;
        }
    }

    pub fn current_protocol(&self) -> Protocols {
        self.current_protocol
            .lock()
            .map(|p| *p)
            .unwrap_or(Protocols::Vpw)
    }

    /// Opens the configured serial port, clears OS buffers, and spawns the background RX thread.
    pub fn open(&self) -> ScantoolResult<()> {
        self.close();
        self.exit_flag.store(false, Ordering::SeqCst);
        self.is_in_dvi_mode.store(false, Ordering::SeqCst);

        let port_name = self
            .port_name
            .lock()
            .map_err(|_| ScantoolError::LockPoisoned)?
            .clone();
        let baud_rate = *self
            .baud_rate
            .lock()
            .map_err(|_| ScantoolError::LockPoisoned)?;

        info!(port = %port_name, baud = baud_rate, "Opening serial port");

        let port = serialport::new(&port_name, baud_rate)
            .timeout(Duration::from_millis(25))
            .open()
            .map_err(|e| {
                error!(error = %e, "Failed to open serial port");
                match e.kind() {
                    serialport::ErrorKind::Io(std::io::ErrorKind::PermissionDenied) => {
                        ScantoolError::PortUsedByAnotherApplication
                    }
                    _ => ScantoolError::Serial(e),
                }
            })?;

        let _ = port.clear(serialport::ClearBuffer::All);

        {
            let mut st = self.state.lock().map_err(|_| ScantoolError::LockPoisoned)?;
            st.rx_buf.clear();
            st.frames.clear();
            st.port = Some(port);
        }

        let state = Arc::clone(&self.state);
        let notify = Arc::clone(&self.notify);
        let exit_flag = Arc::clone(&self.exit_flag);
        let reader_running = Arc::clone(&self.reader_running);
        let dvi_flag = Arc::clone(&self.is_in_dvi_mode);
        let current_proto = Arc::clone(&self.current_protocol);

        let handle = thread::Builder::new()
            .name("scantool-serial-rx".into())
            .spawn(move || {
                Self::background_reader_loop(
                    state,
                    notify,
                    exit_flag,
                    reader_running,
                    dvi_flag,
                    current_proto,
                );
            })?;

        if let Ok(mut slot) = self.reader_thread.lock() {
            *slot = Some(handle);
        }

        Ok(())
    }

    /// Signals the background RX thread to exit, joins its handle, and closes the serial port.
    /// Automatically invoked on [`Drop`].
    pub fn close(&self) {
        self.exit_flag.store(true, Ordering::SeqCst);
        self.notify.notify_all();

        if let Ok(mut slot) = self.reader_thread.lock()
            && let Some(handle) = slot.take()
        {
            let _ = handle.join();
        }

        if let Ok(mut st) = self.state.lock() {
            st.port = None;
            st.rx_buf.clear();
            st.frames.clear();
        }
        self.reader_running.store(false, Ordering::SeqCst);
    }

    pub fn discard_in_buffer(&self) -> ScantoolResult<()> {
        let mut st = self.state.lock().map_err(|_| ScantoolError::LockPoisoned)?;
        st.frames.clear();
        st.rx_buf.clear();
        if let Some(port) = st.port.as_mut() {
            let _ = port.clear(serialport::ClearBuffer::Input);
        }
        Ok(())
    }

    pub fn discard_out_buffer(&self) -> ScantoolResult<()> {
        let mut st = self.state.lock().map_err(|_| ScantoolError::LockPoisoned)?;
        if let Some(port) = st.port.as_mut() {
            let _ = port.clear(serialport::ClearBuffer::Output);
        }
        Ok(())
    }

    pub fn write_str(&self, text: &str) -> ScantoolResult<()> {
        self.write_bytes(text.as_bytes(), 0, text.len())
    }

    pub fn write_bytes(&self, buffer: &[u8], offset: usize, length: usize) -> ScantoolResult<()> {
        let end = offset.saturating_add(length).min(buffer.len());
        let slice = &buffer[offset..end];

        let mut st = self.state.lock().map_err(|_| ScantoolError::LockPoisoned)?;
        let port = st.port.as_mut().ok_or(ScantoolError::ToolDisconnected)?;
        port.write_all(slice)?;
        port.flush()?;
        Ok(())
    }

    /// Computes the DVI 1-byte checksum (`!sum`) across all bytes in `bytearray` except the final byte.
    pub fn calc_checksum(&self, bytearray: &[u8]) -> u8 {
        if bytearray.len() < 2 {
            return 0xFF;
        }
        let sum: u8 = bytearray[..bytearray.len() - 1]
            .iter()
            .fold(0u8, |acc, &b| acc.wrapping_add(b));
        !sum
    }

    /// Waits up to `timeout_ms` for a command response frame matching `search_for_id` (or `second_id`).
    ///
    /// # Errors
    /// * [`ScantoolError::NegativeResponse7F`] if a frame with ID `0x7F` (`127`) is encountered.
    /// * [`ScantoolError::NoResponseTimeout`] if no matching frame arrives before the deadline.
    pub fn search_for_response(
        &self,
        search_for_id: u8,
        second_id: u8,
        timeout_ms: u64,
    ) -> ScantoolResult<Vec<u8>> {
        let deadline = Instant::now() + Duration::from_millis(timeout_ms);
        let bus = J2534Bus::global();

        while Instant::now() < deadline {
            let remaining = deadline.saturating_duration_since(Instant::now());
            bus.wait_command_frame(remaining.min(Duration::from_millis(10)));

            let next_frame = {
                let mut st = self.state.lock().map_err(|_| ScantoolError::LockPoisoned)?;
                st.frames.pop_front()
            };

            if let Some(frame_res) = next_frame {
                let frame = frame_res?;
                if frame.is_empty() {
                    continue;
                }
                let id = frame[0];
                if id == search_for_id || (second_id != 0 && id == second_id) || id == 127 {
                    if id == 127 {
                        return Err(ScantoolError::NegativeResponse7F);
                    }
                    return Ok(frame);
                }
            }
        }

        Err(ScantoolError::NoResponseTimeout)
    }

    /// Reads a single raw byte from `rx_buf` or directly from the serial port (used during ELM ASCII mode).
    pub fn read_raw_byte(&self, timeout: Duration) -> ScantoolResult<Option<u8>> {
        let deadline = Instant::now() + timeout;
        let mut buf = [0u8; 1];

        while Instant::now() < deadline {
            let mut st = self.state.lock().map_err(|_| ScantoolError::LockPoisoned)?;
            if let Some(b) = st.rx_buf.pop_front() {
                return Ok(Some(b));
            }
            if let Some(port) = st.port.as_mut() {
                match port.read(&mut buf) {
                    Ok(1) => return Ok(Some(buf[0])),
                    Ok(_) => {}
                    Err(ref e) if e.kind() == std::io::ErrorKind::TimedOut => {}
                    Err(e) => return Err(ScantoolError::Io(e)),
                }
            } else {
                return Err(ScantoolError::ToolDisconnected);
            }
        }

        Ok(None)
    }

    fn background_reader_loop(
        state: Arc<Mutex<PortState>>,
        notify: Arc<Condvar>,
        exit_flag: Arc<AtomicBool>,
        reader_running: Arc<AtomicBool>,
        is_in_dvi_mode: Arc<AtomicBool>,
        current_protocol: Arc<Mutex<Protocols>>,
    ) {
        reader_running.store(true, Ordering::SeqCst);
        info!("SerialBackgroundThreadProcessor started");

        let mut temp_buf = [0u8; 4096];

        while !exit_flag.load(Ordering::SeqCst) {
            let read_result = {
                let mut st = match state.lock() {
                    Ok(g) => g,
                    Err(_) => break,
                };
                let Some(port) = st.port.as_mut() else {
                    break;
                };
                match port.read(&mut temp_buf) {
                    Ok(0) => Ok(0),
                    Ok(n) => {
                        st.rx_buf.extend(&temp_buf[..n]);
                        Ok(n)
                    }
                    Err(ref e) if e.kind() == std::io::ErrorKind::TimedOut => Ok(0),
                    Err(e) => Err(e),
                }
            };

            if let Err(e) = read_result {
                warn!(error = %e, "Serial read error in background thread");
                if exit_flag.load(Ordering::SeqCst) {
                    break;
                }
                thread::sleep(Duration::from_millis(10));
                continue;
            }

            if !is_in_dvi_mode.load(Ordering::SeqCst) {
                let st = match state.lock() {
                    Ok(g) => g,
                    Err(_) => break,
                };
                let _ = notify.wait_timeout(st, Duration::from_millis(10));
                continue;
            }

            loop {
                let maybe_frame = {
                    let mut st = match state.lock() {
                        Ok(g) => g,
                        Err(_) => return,
                    };
                    Self::try_extract_frame(&mut st.rx_buf)
                };

                let Some(frame_res) = maybe_frame else {
                    break;
                };

                match frame_res {
                    Ok(frame) if !frame.is_empty() => {
                        let proto = current_protocol
                            .lock()
                            .map(|p| *p)
                            .unwrap_or(Protocols::Vpw);
                        let bus = J2534Bus::global();
                        let connected_proto = bus
                            .connected_protocol
                            .lock()
                            .map(|p| *p)
                            .unwrap_or(ProtocolId::Can);

                        if frame[0] == 7 {
                            debug!("Start of Message detected");
                            if let Ok(msg) = PassThruMsg::with_timestamp(
                                connected_proto,
                                TxFlag::NONE,
                                RxStatus::START_OF_MESSAGE,
                                now_micros(),
                                &[],
                            ) {
                                bus.enqueue_network_msg(msg);
                            }
                            continue;
                        }

                        if frame[0] == 8 || frame[0] == 9 {
                            Self::route_network_frame(&frame, proto, connected_proto, bus);
                            continue;
                        }

                        if let Ok(mut st) = state.lock() {
                            st.frames.push_back(Ok(frame));
                        }
                        bus.signal_command_frame();
                    }
                    Err(e) => {
                        if let Ok(mut st) = state.lock() {
                            st.frames.push_back(Err(e));
                        }
                        J2534Bus::global().signal_command_frame();
                    }
                    _ => {}
                }
            }
        }

        reader_running.store(false, Ordering::SeqCst);
        info!("SerialBackgroundThreadProcessor stopped");
    }

    fn try_extract_frame(buf: &mut VecDeque<u8>) -> Option<ScantoolResult<Vec<u8>>> {
        if buf.len() < 3 {
            return None;
        }
        let b0 = buf[0];
        let (header_len, payload_len) = if b0 == 9 {
            if buf.len() < 4 {
                return None;
            }
            (3usize, ((buf[1] as usize) << 8) | (buf[2] as usize))
        } else {
            (2usize, buf[1] as usize)
        };

        let total_len = header_len + payload_len + 1;
        if buf.len() < total_len {
            return None;
        }

        let frame: Vec<u8> = buf.drain(..total_len).collect();
        let sum: u8 = frame[..frame.len() - 1]
            .iter()
            .fold(0u8, |acc, &b| acc.wrapping_add(b));
        let expected = !sum;
        let actual = frame[frame.len() - 1];

        if expected != actual && b0 != 127 {
            return Some(Err(ScantoolError::ChecksumError { expected, actual }));
        }
        if b0 == 127 {
            return Some(Err(ScantoolError::NegativeResponse7F));
        }
        Some(Ok(frame))
    }

    fn route_network_frame(
        frame: &[u8],
        proto: Protocols,
        connected_proto: ProtocolId,
        bus: &J2534Bus,
    ) {
        let ts = now_micros();
        if frame[0] == 8 && frame.len() >= 2 {
            let len = frame[1] as usize;
            let bytes: Option<&[u8]> = match proto {
                Protocols::Aldl => {
                    let end = (2 + len.saturating_sub(1)).min(frame.len());
                    (end > 2).then(|| &frame[2..end])
                }
                Protocols::Vpw => {
                    let end = (2 + len).min(frame.len());
                    (end > 2).then(|| &frame[2..end])
                }
                Protocols::Hscan | Protocols::Mscan | Protocols::Gmlan => {
                    (frame.len() >= 6).then(|| &frame[2..])
                }
                Protocols::NotConnected => None,
            };
            if let Some(payload) = bytes
                && let Ok(msg) = PassThruMsg::with_timestamp(
                    connected_proto,
                    TxFlag::NONE,
                    RxStatus::NONE,
                    ts,
                    payload,
                )
            {
                bus.enqueue_network_msg(msg);
            }
        } else if frame[0] == 9 && frame.len() >= 3 && proto != Protocols::Aldl {
            let len = ((frame[1] as usize) << 8) | (frame[2] as usize);
            let end = (3 + len).min(frame.len());
            if end > 3
                && let Ok(msg) = PassThruMsg::with_timestamp(
                    connected_proto,
                    TxFlag::NONE,
                    RxStatus::NONE,
                    ts,
                    &frame[3..end],
                )
            {
                bus.enqueue_network_msg(msg);
            }
        }
        trace!(frame_len = frame.len(), "Routed network frame");
    }
}

impl Drop for Communication {
    fn drop(&mut self) {
        self.close();
    }
}
