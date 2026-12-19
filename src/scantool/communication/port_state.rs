use std::collections::VecDeque;

use serialport::SerialPort;

use crate::error::ScantoolResult;

pub struct PortState {
    pub port: Option<Box<dyn SerialPort>>,
    pub rx_buf: VecDeque<u8>,
    pub frames: VecDeque<ScantoolResult<Vec<u8>>>,
}
