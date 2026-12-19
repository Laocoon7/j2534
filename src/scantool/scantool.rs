use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use serialport::SerialPortType;
use tracing::error;

use crate::{
    error::{ScantoolError, ScantoolResult},
    j2534::J2534Bus,
    scantool::{
        Details, NetworkFrame, PortStatus, Protocols, aldl::AldlCommands, can::CanCommands,
        communication::Communication, vpw::VpwCommands,
    },
};

/// Default command response timeout in milliseconds (`2000 ms`).
pub const DEFAULT_TIMEOUT_MS: u64 = 2000;

/// High-level controller for an OBDX/DVI serial diagnostic scantool.
///
/// Wraps [`Communication`] and provides typed helpers for device queries, protocol selection,
/// ADC voltage reads, and sending/receiving vehicle network frames across ALDL, VPW, and CAN.
#[derive(Debug)]
pub struct Scantool {
    pub details: Details,
    pub communication: Communication,
    pub is_protocol_connected: bool,
}

impl Default for Scantool {
    fn default() -> Self {
        Self::new()
    }
}

impl Scantool {
    pub fn new() -> Self {
        Self {
            details: Details::default(),
            communication: Communication::new(),
            is_protocol_connected: false,
        }
    }

    pub fn aldl_commands(&self) -> AldlCommands<'_> {
        AldlCommands::new(&self.communication)
    }

    pub fn vpw_commands(&self) -> VpwCommands<'_> {
        VpwCommands::new(&self.communication)
    }

    pub fn can_commands(&self) -> CanCommands<'_> {
        CanCommands::new(&self.communication)
    }

    /// Enumerates available host serial ports.
    ///
    /// # Errors
    /// Returns [`ScantoolError::NoComportsAvailable`] if no serial interfaces are detected.
    pub fn available_ports() -> ScantoolResult<Vec<SerialPortType>> {
        let ports = serialport::available_ports()?;
        if ports.is_empty() {
            return Err(ScantoolError::NoComportsAvailable);
        }
        Ok(ports.into_iter().map(|p| p.port_type).collect())
    }

    pub fn is_tool_connected(&self) -> bool {
        self.communication.is_open()
    }

    pub fn reset_to_defaults(&mut self) {
        self.communication.set_current_protocol(Protocols::Vpw);
        let _ = self.disconnect_port();
        self.is_protocol_connected = false;
        self.details = Details::default();
    }

    /// Opens the specified serial `port` at `921_600` baud with 32 KB TX/RX buffers.
    pub fn connect_port(&mut self, port: &str) -> PortStatus {
        if port.is_empty() {
            return PortStatus::Failed;
        }
        if !self.communication.is_open() {
            if let Ok(mut name) = self.communication.port_name.lock() {
                *name = port.to_string();
            }
            if let Ok(mut baud) = self.communication.baud_rate.lock() {
                *baud = 921_600;
            }
            if let Ok(mut wbuf) = self.communication.write_buffer_size.lock() {
                *wbuf = 32_768;
            }
            if let Ok(mut rbuf) = self.communication.read_buffer_size.lock() {
                *rbuf = 32_768;
            }
            match self.communication.open() {
                Ok(()) => PortStatus::Ok,
                Err(ScantoolError::PortUsedByAnotherApplication) => {
                    PortStatus::UsedByAnotherApplication
                }
                Err(e) => {
                    error!(error = %e, "Failed to connect port");
                    PortStatus::Failed
                }
            }
        } else {
            PortStatus::Ok
        }
    }

    pub fn clear_rx_buffer(&self) {
        let _ = self.communication.discard_in_buffer();
        J2534Bus::global().clear_network_queue();
    }

    pub fn clear_tx_buffer(&self) {
        let _ = self.communication.discard_out_buffer();
    }

    pub fn disconnect_port(&mut self) -> bool {
        self.communication.close();
        !self.communication.is_open()
    }

    /// Switches the adapter from ASCII ELM mode into binary DVI mode (`DXDP1 \r`) and enables
    /// background binary frame parsing.
    pub fn change_to_dvi_protocol(&self) -> ScantoolResult<String> {
        let req = "DXDP1";
        self.communication.write_str(&format!("{req} \r"))?;
        let _ = self.elm_search_for_response(req)?;
        self.communication
            .is_in_dvi_mode
            .store(true, Ordering::SeqCst);
        Ok("OK".to_string())
    }

    /// Reads an ASCII response line in ELM mode until `\r` (ignoring command echo) and waits for `>`.
    pub fn elm_search_for_response(&self, request: &str) -> ScantoolResult<String> {
        let deadline = Instant::now() + Duration::from_millis(1000);
        let mut line = String::new();

        while Instant::now() < deadline {
            if let Some(byte) = self
                .communication
                .read_raw_byte(Duration::from_millis(25))?
            {
                if byte == b'\r' {
                    if !line.contains(request) {
                        let _ = self.elm_find_idle();
                        return Ok(line.replace('\r', ""));
                    }
                    line.clear();
                } else {
                    line.push(byte as char);
                }
            }
        }
        let _ = self.elm_find_idle();
        Ok(String::new())
    }

    fn elm_find_idle(&self) -> ScantoolResult<bool> {
        let deadline = Instant::now() + Duration::from_millis(500);
        while Instant::now() < deadline {
            if let Some(byte) = self
                .communication
                .read_raw_byte(Duration::from_millis(25))?
                && byte == b'>'
            {
                return Ok(true);
            }
        }
        Ok(false)
    }

    fn send_cmd_ascii(&self, cmd_id: u8, sub_cmd: u8, timeout_ms: u64) -> ScantoolResult<String> {
        let mut cmd = vec![cmd_id, 1, sub_cmd, 0];
        let len = cmd.len();
        cmd[len - 1] = self.communication.calc_checksum(&cmd);
        let resp_id = cmd[0].wrapping_add(16);
        self.communication.write_bytes(&cmd, 0, len)?;
        let resp = self
            .communication
            .search_for_response(resp_id, 0, timeout_ms)?;
        if resp.len() < 4 {
            return Err(ScantoolError::ResponseTooShort {
                index: 3,
                len: resp.len(),
            });
        }
        Ok(resp[3..resp.len() - 1].iter().map(|&b| b as char).collect())
    }

    /// Queries the adapter's cable identifier string (Command `0x22`, Sub-command `0x03`, 50 ms timeout).
    pub fn get_cable_name(&self) -> ScantoolResult<String> {
        self.send_cmd_ascii(34, 3, 50)
    }

    /// Queries the adapter's model number string (Command `0x22`, Sub-command `0x02`).
    pub fn get_model_number(&self) -> ScantoolResult<String> {
        self.send_cmd_ascii(34, 2, DEFAULT_TIMEOUT_MS)
    }

    /// Queries the adapter's onboard microcontroller/processor string (Command `0x22`, Sub-command `0x07`).
    pub fn get_processor(&self) -> ScantoolResult<String> {
        self.send_cmd_ascii(34, 7, DEFAULT_TIMEOUT_MS)
    }

    /// Queries the adapter's hardware revision formatted as `"major.minor.patch.build"`.
    pub fn get_hardware_version(&self) -> ScantoolResult<String> {
        let mut cmd = vec![34, 1, 0, 0];
        cmd[3] = self.communication.calc_checksum(&cmd);
        self.communication.write_bytes(&cmd, 0, 4)?;
        let resp = self
            .communication
            .search_for_response(50, 0, DEFAULT_TIMEOUT_MS)?;
        if resp.len() < 7 {
            return Err(ScantoolError::ResponseTooShort {
                index: 6,
                len: resp.len(),
            });
        }
        Ok(format!("{}.{}.{}.{}", resp[3], resp[4], resp[5], resp[6]))
    }

    /// Queries the adapter's firmware revision formatted as `"major.minor.patch.build"`.
    pub fn get_firmware_version(&self) -> ScantoolResult<String> {
        let mut cmd = vec![34, 1, 1, 0];
        cmd[3] = self.communication.calc_checksum(&cmd);
        self.communication.write_bytes(&cmd, 0, 4)?;
        let resp = self
            .communication
            .search_for_response(50, 0, DEFAULT_TIMEOUT_MS)?;
        if resp.len() < 7 {
            return Err(ScantoolError::ResponseTooShort {
                index: 6,
                len: resp.len(),
            });
        }
        Ok(format!("{}.{}.{}.{}", resp[3], resp[4], resp[5], resp[6]))
    }

    /// Queries the adapter's unique hardware serial identifier as an uppercase hexadecimal string.
    pub fn get_unique_id(&self) -> ScantoolResult<String> {
        let mut cmd = vec![34, 1, 4, 0];
        cmd[3] = self.communication.calc_checksum(&cmd);
        self.communication.write_bytes(&cmd, 0, 4)?;
        let resp = self
            .communication
            .search_for_response(50, 0, DEFAULT_TIMEOUT_MS)?;
        if resp.len() < 5 {
            return Err(ScantoolError::ResponseTooShort {
                index: 4,
                len: resp.len(),
            });
        }
        Ok(resp[3..resp.len() - 1]
            .iter()
            .map(|b| format!("{b:02X}"))
            .collect())
    }

    /// Configures the active vehicle bus protocol on the hardware (Command `0x31`).
    pub fn set_obd_protocol(&self, proto: Protocols) -> ScantoolResult<u8> {
        let mut cmd = vec![49, 2, 1, proto as u8, 0];
        cmd[4] = self.communication.calc_checksum(&cmd);
        self.communication.write_bytes(&cmd, 0, 5)?;
        let resp = self
            .communication
            .search_for_response(65, 0, DEFAULT_TIMEOUT_MS)?;
        if resp.len() < 4 {
            return Err(ScantoolError::ResponseTooShort {
                index: 3,
                len: resp.len(),
            });
        }
        self.communication.set_current_protocol(proto);
        Ok(resp[3])
    }

    /// Reads a 16-bit big-endian raw ADC value from `channel` (Command `0x3A`, 8000 ms timeout).
    pub fn read_adc(&self, channel: u8) -> ScantoolResult<i32> {
        let mut cmd = vec![58, 2, 0, channel, 0];
        cmd[4] = self.communication.calc_checksum(&cmd);
        self.communication.write_bytes(&cmd, 0, 5)?;
        let resp = self.communication.search_for_response(74, 0, 8000)?;
        if resp.len() < 6 {
            return Err(ScantoolError::ResponseTooShort {
                index: 5,
                len: resp.len(),
            });
        }
        Ok((resp[4] as i32) * 256 + (resp[5] as i32))
    }

    /// Waits for and decodes a single incoming vehicle [`NetworkFrame`] (Command IDs `0x08` or `0x09`).
    ///
    /// Extracts the arbitration/header ID (1 byte for ALDL, 3 bytes for VPW, 4 bytes for CAN/GMLAN)
    /// and payload bytes according to the active [`Protocols`] setting.
    pub fn get_network_frame(&self, timeout_ms: u64) -> ScantoolResult<NetworkFrame> {
        let resp = self.communication.search_for_response(8, 9, timeout_ms)?;
        let proto = self.communication.current_protocol();
        let mut frame = NetworkFrame::default();

        if resp.first() == Some(&8) && resp.len() >= 3 {
            let len = resp[1] as usize;
            match proto {
                Protocols::Aldl if resp.len() >= 4 => {
                    frame.id = resp[2] as i64;
                    let end = (3 + len.saturating_sub(1)).min(resp.len());
                    frame.data = resp[3..end].to_vec();
                }
                Protocols::Vpw if resp.len() >= 6 => {
                    frame.id =
                        ((resp[2] as i64) << 16) | ((resp[3] as i64) << 8) | (resp[4] as i64);
                    let end = (5 + len.saturating_sub(3)).min(resp.len());
                    frame.data = resp[5..end].to_vec();
                }
                Protocols::Hscan | Protocols::Gmlan | Protocols::Mscan if resp.len() >= 7 => {
                    frame.id = ((resp[2] as i64) << 24)
                        | ((resp[3] as i64) << 16)
                        | ((resp[4] as i64) << 8)
                        | (resp[5] as i64);
                    let end = (6 + len.saturating_sub(4)).min(resp.len());
                    frame.data = resp[6..end].to_vec();
                }
                _ => {}
            }
        } else if resp.first() == Some(&9) && resp.len() >= 4 && proto != Protocols::Aldl {
            let len = ((resp[1] as usize) << 8) | (resp[2] as usize);
            match proto {
                Protocols::Vpw if resp.len() >= 7 => {
                    frame.id =
                        ((resp[3] as i64) << 16) | ((resp[4] as i64) << 8) | (resp[5] as i64);
                    let end = (6 + len.saturating_sub(3)).min(resp.len());
                    frame.data = resp[6..end].to_vec();
                }
                Protocols::Hscan | Protocols::Gmlan | Protocols::Mscan if resp.len() >= 8 => {
                    frame.id = ((resp[3] as i64) << 24)
                        | ((resp[4] as i64) << 16)
                        | ((resp[5] as i64) << 8)
                        | (resp[6] as i64);
                    let end = (7 + len.saturating_sub(4)).min(resp.len());
                    frame.data = resp[7..end].to_vec();
                }
                _ => {}
            }
        }

        Ok(frame)
    }

    /// Encodes and transmits a vehicle bus frame with arbitration `id` and `data` payload.
    ///
    /// Automatically selects DVI command `0x10` (1-byte length) for payloads $\le 250$ bytes or
    /// `0x11` (2-byte big-endian length) for larger payloads, appends a bitwise-NOT checksum,
    /// and verifies the adapter's ACK status byte (`0x00`).
    pub fn write_network_frame(
        &self,
        id: i64,
        data: &[u8],
        timeout_ms: u64,
    ) -> ScantoolResult<Vec<u8>> {
        let proto = self.communication.current_protocol();
        let cmd_byte = if data.len() > 250 { 17u8 } else { 16u8 };

        let mut packet = Vec::new();
        packet.push(cmd_byte);

        match proto {
            Protocols::Aldl => {
                let frame_len = data.len() + 1;
                if cmd_byte == 16 {
                    packet.push(frame_len as u8);
                } else {
                    packet.push(((frame_len >> 8) & 0xFF) as u8);
                    packet.push((frame_len & 0xFF) as u8);
                }
                packet.push((id & 0xFF) as u8);
                packet.extend_from_slice(data);
            }
            Protocols::Vpw => {
                let frame_len = data.len() + 3;
                if cmd_byte == 16 {
                    packet.push(frame_len as u8);
                } else {
                    packet.push(((frame_len >> 8) & 0xFF) as u8);
                    packet.push((frame_len & 0xFF) as u8);
                }
                packet.push(((id >> 16) & 0xFF) as u8);
                packet.push(((id >> 8) & 0xFF) as u8);
                packet.push((id & 0xFF) as u8);
                packet.extend_from_slice(data);
            }
            Protocols::Hscan | Protocols::Gmlan | Protocols::Mscan => {
                let frame_len = data.len() + 4;
                if cmd_byte == 16 {
                    packet.push(frame_len as u8);
                } else {
                    packet.push(((frame_len >> 8) & 0xFF) as u8);
                    packet.push((frame_len & 0xFF) as u8);
                }
                packet.push(((id >> 24) & 0xFF) as u8);
                packet.push(((id >> 16) & 0xFF) as u8);
                packet.push(((id >> 8) & 0xFF) as u8);
                packet.push((id & 0xFF) as u8);
                packet.extend_from_slice(data);
            }
            Protocols::NotConnected => return Err(ScantoolError::FailedWritingToNetwork),
        }

        packet.push(0); // checksum placeholder
        let len = packet.len();
        packet[len - 1] = self.communication.calc_checksum(&packet);

        self.communication.write_bytes(&packet, 0, len)?;
        let resp = self
            .communication
            .search_for_response(cmd_byte + 16, 0, timeout_ms)?;

        if resp.len() >= 3 && resp[0] == cmd_byte + 16 && resp[2] == 0 {
            Ok(resp)
        } else {
            Err(ScantoolError::FailedWritingToNetwork)
        }
    }

    /// Asynchronous wrapper around [`Scantool::get_network_frame`] that yields via [`smol::Timer`]
    /// in 5 ms increments until a frame arrives or `timeout` expires.
    pub async fn get_network_frame_async(&self, timeout: Duration) -> ScantoolResult<NetworkFrame> {
        let deadline = Instant::now() + timeout;
        loop {
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                return Err(ScantoolError::NoResponseTimeout);
            }
            match self.get_network_frame(remaining.as_millis().min(50) as u64) {
                Ok(frame) => return Ok(frame),
                Err(ScantoolError::NoResponseTimeout) => {
                    smol::Timer::after(Duration::from_millis(5)).await;
                }
                Err(e) => return Err(e),
            }
        }
    }
}
