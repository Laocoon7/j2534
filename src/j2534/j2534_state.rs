use std::collections::VecDeque;
use std::time::Instant;

use crate::{
    baud_rate::BaudRate,
    error::{J2534Error, J2534Result},
    j2534::filter_entry::FilterEntry,
    pass_thru_msg::PassThruMsg,
    protocol_id::ProtocolId,
    scantool::Scantool,
};

/// Internal mutable session state for an active [`J2534`] instance.
#[derive(Debug, Default)]
pub(crate) struct J2534State {
    pub unique_serial: String,
    pub network_queue: VecDeque<PassThruMsg>,
    pub tool: Scantool,
    pub is_tool_connected: bool,
    pub periodic_msg_ids: Vec<u32>,
    pub filters: Vec<FilterEntry>,
    pub device_id: u32,
    pub protocol_channel_id: u32,
    pub connected_protocol: Option<ProtocolId>,
    pub requested_baud_rate: Option<BaudRate>,
    pub loopback_status: u32,
    pub gmlan_high_speed_enabled: u32,
    pub can_is_extended_byte_enabled: bool,
    pub can_extended_byte_value: u8,
    pub gmlan_auto_high_speed_switch: bool,
    pub vpw_4x_enabled: bool,
    pub vpw_4x_timeout_start: Option<Instant>,
    pub last_error: Option<String>,
}

impl J2534State {
    /// Disconnects the serial port, clears queues/filters/periodic IDs, and restores default protocol flags.
    pub fn reset_to_defaults(&mut self) {
        self.tool.disconnect_port();
        self.is_tool_connected = false;
        self.tool = Scantool::default();
        self.network_queue.clear();
        self.device_id = 0;
        self.protocol_channel_id = 0;
        self.connected_protocol = None;
        self.filters.clear();
        self.periodic_msg_ids.clear();
        self.can_is_extended_byte_enabled = false;
        self.can_extended_byte_value = 254;
        self.loopback_status = 0;
        self.gmlan_high_speed_enabled = 0;
        self.vpw_4x_enabled = false;
        self.vpw_4x_timeout_start = None;
    }

    /// Validates that the scantool is connected and matches `device_id`.
    pub fn ensure_device_open(&self, device_id: u32) -> J2534Result<()> {
        if !self.is_tool_connected {
            return Err(J2534Error::DeviceNotOpen);
        }
        if self.device_id != device_id {
            return Err(J2534Error::InvalidDeviceId {
                expected: self.device_id,
                actual: device_id,
            });
        }
        Ok(())
    }

    /// Validates that the scantool is connected and matches `channel_id`.
    pub fn ensure_channel_open(&self, channel_id: u32) -> J2534Result<()> {
        if !self.is_tool_connected {
            return Err(J2534Error::DeviceNotOpen);
        }
        if self.protocol_channel_id != channel_id {
            return Err(J2534Error::InvalidChannelId {
                expected: self.protocol_channel_id,
                actual: channel_id,
            });
        }
        Ok(())
    }

    fn enqueue_msg(&mut self, msg: PassThruMsg) {
        self.network_queue.push_back(msg);
    }

    fn is_can_family(proto: ProtocolId) -> bool {
        matches!(
            proto,
            ProtocolId::Iso15765
                | ProtocolId::Iso15765Ps
                | ProtocolId::SwIso15765Ps
                | ProtocolId::SwCanPs
                | ProtocolId::Can
                | ProtocolId::CanPs
        )
    }

    fn is_vpw_family(proto: ProtocolId) -> bool {
        matches!(proto, ProtocolId::J1850Vpw | ProtocolId::J1850VpwPs)
    }

    fn map_can_baud_index(baud: BaudRate) -> J2534Result<u8> {
        match baud {
            BaudRate::CAN_33333 => Ok(0),
            BaudRate::CAN_50000 => Ok(1),
            BaudRate::CAN_83333 => Ok(2),
            BaudRate::CAN_100000 => Ok(3),
            BaudRate::CAN_125000 => Ok(4),
            BaudRate::CAN_250000 => Ok(5),
            BaudRate::CAN_500000 => Ok(6),
            BaudRate::CAN_1000000 => Ok(7),
            BaudRate::CAN_200000 => Ok(8),
            BaudRate::CAN_400000 => Ok(9),
            _ => Err(J2534Error::InvalidBaudRate),
        }
    }
}
