use std::error::Error;
use std::fmt::{self, Display, Formatter};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DirectStorageError {
    ExceedsStaging { size: u64, staging_size: u64 },
    DeviceLost,
    OutOfMemory,
    Unexpected(String),
}

impl Display for DirectStorageError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::ExceedsStaging { size, staging_size } => write!(
                formatter,
                "A write of {} bytes exceeds the staging buffer of {} bytes",
                size, staging_size
            ),
            Self::DeviceLost => write!(formatter, "The device was lost"),
            Self::OutOfMemory => write!(formatter, "Out of memory"),
            Self::Unexpected(what) => write!(formatter, "Unexpected error: {}", what),
        }
    }
}

impl Error for DirectStorageError {}
