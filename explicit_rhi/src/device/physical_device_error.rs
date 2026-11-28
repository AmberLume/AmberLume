use std::error::Error;
use std::fmt::{self, Display, Formatter};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PhysicalDeviceError {
    SurfaceLost,
    OutOfMemory,
    Unexpected(String),
}

impl Display for PhysicalDeviceError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::SurfaceLost => write!(formatter, "The surface was lost"),
            Self::OutOfMemory => write!(formatter, "Out of memory"),
            Self::Unexpected(what) => write!(formatter, "Unexpected error: {}", what),
        }
    }
}

impl Error for PhysicalDeviceError {}
