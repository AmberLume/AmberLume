use crate::settings::bindless_limits::BindlessLimits;
use crate::settings::validation::Validation;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RhiSettings {
    pub validation: Validation,
    pub frames_in_flight: u32,
    pub staging_size: u64,
    pub bindless: BindlessLimits,
}
