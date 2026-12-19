use serialport::SerialPortType;

/// Supported OBDX USB Vendor/Product ID pairs.
pub const OBDX_USB_IDS: &[(u16, u16)] = &[
    (0x0483, 0x5740), // STMicroelectronics / OBDX Pro
    (0x370B, 0x0011), // OBDX Pro
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ComPortInfo {
    pub name: String,
    pub description: String,
}

pub fn get_com_ports_info_fast() -> Vec<ComPortInfo> {
    let Ok(ports) = serialport::available_ports() else {
        return Vec::new();
    };

    ports
        .into_iter()
        .filter_map(|port| match port.port_type {
            SerialPortType::UsbPort(usb) if OBDX_USB_IDS.contains(&(usb.vid, usb.pid)) => {
                Some(ComPortInfo {
                    name: port.port_name,
                    description: "OBDX Pro Serial".to_string(),
                })
            }
            _ => None,
        })
        .collect()
}
