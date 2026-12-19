use crate::{
    error::{ScantoolError, ScantoolResult},
    scantool::{DEFAULT_TIMEOUT_MS, aldl::AldlFilter, communication::Communication},
};

pub struct AldlCommands<'a> {
    serial: &'a Communication,
}

impl<'a> AldlCommands<'a> {
    pub fn new(serial: &'a Communication) -> Self {
        Self { serial }
    }

    fn send_and_wait(&self, mut cmd: Vec<u8>) -> ScantoolResult<Vec<u8>> {
        let len = cmd.len();
        cmd[len - 1] = self.serial.calc_checksum(&cmd);
        let resp_id = cmd[0].wrapping_add(16);
        self.serial.write_bytes(&cmd, 0, len)?;
        self.serial
            .search_for_response(resp_id, 0, DEFAULT_TIMEOUT_MS)
    }

    pub fn get_rx_filter_entire(&self, filter_num: u8) -> ScantoolResult<AldlFilter> {
        let resp = self.send_and_wait(vec![50, 2, 0, filter_num, 0])?;
        if resp.len() < 8 {
            return Err(ScantoolError::ResponseTooShort {
                index: 7,
                len: resp.len(),
            });
        }
        Ok(AldlFilter {
            num: filter_num,
            id: resp[4],
            mask: resp[5],
            filter_type: resp[6],
            enabled: resp[7],
        })
    }

    pub fn reset_settings(&self) -> ScantoolResult<Vec<u8>> {
        self.send_and_wait(vec![50, 1, 37, 0])
    }
}
