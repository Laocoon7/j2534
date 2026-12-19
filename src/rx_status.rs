bitflags::bitflags! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
    #[repr(transparent)]
    pub struct RxStatus: u32 {
        const NONE = 0x0;
        const TX_MSG_TYPE = 0x1;
        const START_OF_MESSAGE = 0x2;
        const RX_BREAK = 0x4;
        const TX_INDICATION_SUCCESS = 0x8;
        const ISO15765_PADDING_ERROR = 0x10;
        const ERROR_INDICATION = 0x20;
        const BUFFER_OVERFLOW = 0x40;
        const ISO15765_ADDR_TYPE = 0x80;
        const CAN_29BIT_ID = 0x100;
        const TX_FAILED = 0x200;
        const SW_CAN_HV_RX = 0x10000;
        const SW_CAN_HS_RX = 0x20000;
        const SW_CAN_NS_RX = 0x40000;
    }
}
