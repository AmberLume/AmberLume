use std::error::Error;
use std::fmt::{self, Display, Formatter};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SamplerError {
    OutOfMemory,
    Unexpected(String),
}

impl Display for SamplerError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::OutOfMemory => write!(formatter, "Out of memory"),
            Self::Unexpected(what) => write!(formatter, "Unexpected error: {}", what),
        }
    }
}

impl Error for SamplerError {}
