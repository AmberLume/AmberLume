use std::error::Error;
use std::fmt::{self, Display, Formatter};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DeviceError {
    Unsupported(String),
    InUse,
    DeviceLost,
    OutOfMemory,
    Unexpected(String),
}

impl Display for DeviceError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unsupported(what) => write!(formatter, "Not supported: {}", what),
            Self::InUse => write!(formatter, "Still in use by the parts created from it"),
            Self::DeviceLost => write!(formatter, "The device was lost"),
            Self::OutOfMemory => write!(formatter, "Out of memory"),
            Self::Unexpected(what) => write!(formatter, "Unexpected error: {}", what),
        }
    }
}

impl Error for DeviceError {}
