bitflags::bitflags! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
    #[repr(transparent)]
    pub struct TxFlag: u32 {
        const NONE = 0x0;
        const ISO15765_FRAME_PAD = 0x40;
        const ISO15765_ADDR_TYPE = 0x80;
        const CAN_29BIT_ID = 0x100;
        const WAIT_P3_MIN_ONLY = 0x200;
        const SW_CAN_HV_TX = 0x400;
        const SCI_MODE = 0x400000;
        const SCI_TX_VOLTAGE = 0x800000;
    }
}
