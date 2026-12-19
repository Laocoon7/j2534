use crate::config_parameter::ConfigParameter;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SConfig {
    pub parameter: ConfigParameter,
    pub value: u32,
}
