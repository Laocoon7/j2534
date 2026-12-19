pub mod error;
pub mod j2534;
pub mod scantool;
pub mod tools;

pub mod baud_rate;
pub mod config_parameter;
pub mod connect_flag;
pub mod filter_type;
pub mod get_device_info;
pub mod ioctl;
pub mod pass_thru_msg;
pub mod pin_number;
pub mod pin_voltage;
pub mod protocol_id;
pub mod protocol_pin_number;
pub mod rx_status;
pub mod sconfig;
pub mod sdevice;
pub mod sparam;
pub mod tx_flag;

pub mod prelude {
    pub use crate::error::J2534Result;

    pub use crate::tools::get_com_ports_info_fast;

    pub use crate::scantool::{PortStatus, Protocols, Scantool};
}
