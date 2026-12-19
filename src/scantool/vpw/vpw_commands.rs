use crate::{
    error::{ScantoolError, ScantoolResult},
    scantool::{DEFAULT_TIMEOUT_MS, communication::Communication, vpw::VpwSingleFilter},
};

pub struct VpwCommands<'a> {
    serial: &'a Communication,
    single_filter: VpwSingleFilter,
}

impl<'a> VpwCommands<'a> {
    pub fn new(serial: &'a Communication) -> Self {
        Self {
            serial,
            single_filter: VpwSingleFilter::default(),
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

    pub fn set_entire_filter(
        &self,
        num: u8,
        pattern: u32,
        mask: u32,
        filter_type: u8,
        enabled: u8,
    ) -> ScantoolResult<Vec<u8>> {
        let cmd = vec![
            51,
            10,
            5,
            num,
            filter_type,
            enabled,
            ((pattern >> 16) & 0xFF) as u8,
            ((pattern >> 8) & 0xFF) as u8,
            (pattern & 0xFF) as u8,
            ((mask >> 16) & 0xFF) as u8,
            ((mask >> 8) & 0xFF) as u8,
            (mask & 0xFF) as u8,
            0,
        ];
        self.send_and_wait(cmd)
    }

    pub fn get_to_filter(&mut self) -> ScantoolResult<VpwSingleFilter> {
        let resp = self.send_and_wait(vec![51, 1, 0, 0])?;
        if resp.len() < 5 {
            return Err(ScantoolError::ResponseTooShort {
                index: 4,
                len: resp.len(),
            });
        }
        self.single_filter.id = u64::from(resp[3]);
        self.single_filter.enabled = resp[4];
        Ok(self.single_filter)
    }

    pub fn get_mask(&mut self) -> ScantoolResult<VpwSingleFilter> {
        let resp = self.send_and_wait(vec![51, 1, 4, 0])?;
        if resp.len() < 7 {
            return Err(ScantoolError::ResponseTooShort {
                index: 6,
                len: resp.len(),
            });
        }
        self.single_filter.id =
            ((resp[3] as u64) << 16) | ((resp[4] as u64) << 8) | (resp[5] as u64);
        self.single_filter.enabled = resp[6];
        Ok(self.single_filter)
    }

    pub fn set_mask(&self, id: i64, enabled: u8) -> ScantoolResult<Vec<u8>> {
        let cmd = vec![
            51,
            5,
            4,
            ((id >> 16) & 0xFF) as u8,
            ((id >> 8) & 0xFF) as u8,
            (id & 0xFF) as u8,
            enabled,
            0,
        ];
        self.send_and_wait(cmd)
    }

    pub fn get_write_idle_timeout_value(&self) -> ScantoolResult<i32> {
        let resp = self.send_and_wait(vec![51, 1, 9, 0])?;
        if resp.len() < 5 {
            return Err(ScantoolError::ResponseTooShort {
                index: 4,
                len: resp.len(),
            });
        }
        Ok((resp[3] as i32) * 256 + (resp[4] as i32))
    }

    pub fn reset_to_defaults(&self) -> ScantoolResult<Vec<u8>> {
        self.send_and_wait(vec![51, 1, 15, 0])
    }
}
