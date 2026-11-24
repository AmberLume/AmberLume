use std::error::Error;
use std::fmt::{self, Display, Formatter};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ExplicitRhiError {
    Unavailable,
    Unsupported(String),
    InUse,
    OutOfMemory,
    Unexpected(String),
}

impl Display for ExplicitRhiError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unavailable => write!(formatter, "The graphics API is not available"),
            Self::Unsupported(what) => write!(formatter, "Not supported: {}", what),
            Self::InUse => write!(formatter, "Still in use by the parts created from it"),
            Self::OutOfMemory => write!(formatter, "Out of memory"),
            Self::Unexpected(what) => write!(formatter, "Unexpected error: {}", what),
        }
    }
}

impl Error for ExplicitRhiError {}
