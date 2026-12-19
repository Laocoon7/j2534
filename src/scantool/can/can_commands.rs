use crate::{
    error::{ScantoolError, ScantoolResult},
    scantool::{DEFAULT_TIMEOUT_MS, can::CanFilter, communication::Communication},
};

pub struct CanCommands<'a> {
    serial: &'a Communication,
    filter: CanFilter,
}

impl<'a> CanCommands<'a> {
    pub fn new(serial: &'a Communication) -> Self {
        Self {
            serial,
            filter: CanFilter::default(),
        }
    }

    fn send_and_wait(&self, mut cmd: Vec<u8>) -> ScantoolResult<Vec<u8>> {
        let len = cmd.len();
        cmd[len - 1] = self.serial.calc_checksum(&cmd);
        let resp_id = cmd[0].wrapping_add(16);
        self.serial.write_bytes(&cmd, 0, len)?;
        self.serial
            .search_for_response(resp_id, 0, DEFAULT_TIMEOUT_MS)
    }

    pub fn get_rx_filter_entire(
        &mut self,
        filter_num: u8,
        is_extended: u8,
    ) -> ScantoolResult<CanFilter> {
        let resp = self.send_and_wait(vec![52, 3, 0, filter_num, is_extended, 0])?;
        if resp.len() < 19 {
            return Err(ScantoolError::ResponseTooShort {
                index: 18,
                len: resp.len(),
            });
        }
        let read_u32 = |off: usize| -> i64 {
            ((resp[off] as i64) << 24)
                | ((resp[off + 1] as i64) << 16)
                | ((resp[off + 2] as i64) << 8)
                | (resp[off + 3] as i64)
        };
        self.filter.is_extended = is_extended;
        self.filter.filter_type = resp[5];
        self.filter.enabled = resp[6];
        self.filter.id = read_u32(7);
        self.filter.mask = read_u32(11);
        self.filter.flow = read_u32(15);
        Ok(self.filter)
    }

    pub fn clear_all_filters(&self) -> ScantoolResult<Vec<u8>> {
        self.send_and_wait(vec![52, 1, 36, 0])
    }

    pub fn reset_can(&self) -> ScantoolResult<Vec<u8>> {
        self.send_and_wait(vec![52, 1, 67, 0])
    }
}
