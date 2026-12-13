use std::error::Error;
use std::fmt::{self, Display, Formatter};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BindlessError {
    OutOfIndices(&'static str),
    OutOfMemory,
    Unexpected(String),
}

impl Display for BindlessError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::OutOfIndices(what) => write!(formatter, "No free index left for {}", what),
            Self::OutOfMemory => write!(formatter, "Out of memory"),
            Self::Unexpected(what) => write!(formatter, "Unexpected error: {}", what),
        }
    }
}

impl Error for BindlessError {}
