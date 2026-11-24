use std::error::Error;
use std::fmt::{self, Display, Formatter};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TargetError {
    Unsupported(String),
    ImageNotPresented,
    SurfaceLost,
    DeviceLost,
    OutOfMemory,
    Unexpected(String),
}

impl Display for TargetError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unsupported(what) => write!(formatter, "Not supported: {}", what),
            Self::ImageNotPresented => write!(formatter, "The previous image was not presented"),
            Self::SurfaceLost => write!(formatter, "The surface was lost"),
            Self::DeviceLost => write!(formatter, "The device was lost"),
            Self::OutOfMemory => write!(formatter, "Out of memory"),
            Self::Unexpected(what) => write!(formatter, "Unexpected error: {}", what),
        }
    }
}

impl Error for TargetError {}
