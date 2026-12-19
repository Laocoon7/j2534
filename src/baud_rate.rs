#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(transparent)]
pub struct BaudRate(pub u32);

impl BaudRate {
    pub const ISO9141_10400: Self = Self(10_400);
    pub const ISO9141_10000: Self = Self(10_000);
    pub const ISO14230_10400: Self = Self(10_400);
    pub const ISO14230_10000: Self = Self(10_000);
    pub const J1850_PWM_41600: Self = Self(41_600);
    pub const J1850_PWM_83300: Self = Self(83_300);
    pub const J1850_VPW_10400: Self = Self(10_400);
    pub const J1850_VPW_41600: Self = Self(41_600);
    pub const CAN_33333: Self = Self(33_333);
    pub const CAN_50000: Self = Self(50_000);
    pub const CAN_83333: Self = Self(83_333);
    pub const CAN_100000: Self = Self(100_000);
    pub const CAN_125000: Self = Self(125_000);
    pub const CAN_200000: Self = Self(200_000);
    pub const CAN_250000: Self = Self(250_000);
    pub const CAN_400000: Self = Self(400_000);
    pub const CAN_500000: Self = Self(500_000);
    pub const CAN_1000000: Self = Self(1_000_000);
    pub const ISO15765_125000: Self = Self(125_000);
    pub const ISO15765_250000: Self = Self(250_000);
    pub const ISO15765_500000: Self = Self(500_000);
    pub const GM_UART_8192: Self = Self(0x2000);
    pub const GM_UART_160: Self = Self(160);

    #[inline]
    pub const fn as_u32(self) -> u32 {
        self.0
    }
}

impl From<u32> for BaudRate {
    fn from(value: u32) -> Self {
        Self(value)
    }
}

impl From<BaudRate> for u32 {
    fn from(rate: BaudRate) -> Self {
        rate.0
    }
}
