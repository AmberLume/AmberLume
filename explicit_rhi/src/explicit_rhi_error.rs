use std::error::Error;
use std::fmt::{self, Display, Formatter};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ExplicitRhiError {
    Unavailable,
    Unsupported(String),
    OutOfMemory,
    Unexpected(String),
}

impl Display for ExplicitRhiError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unavailable => write!(formatter, "The graphics API is not available"),
            Self::Unsupported(what) => write!(formatter, "Not supported: {}", what),
            Self::OutOfMemory => write!(formatter, "Out of memory"),
            Self::Unexpected(what) => write!(formatter, "Unexpected error: {}", what),
        }
    }
}

impl Error for ExplicitRhiError {}
