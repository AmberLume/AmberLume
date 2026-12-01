use std::error::Error;
use std::fmt::{self, Display, Formatter};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CommandBufferError {
    OutOfMemory,
    Unexpected(String),
}

impl Display for CommandBufferError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::OutOfMemory => write!(formatter, "Out of memory"),
            Self::Unexpected(what) => write!(formatter, "Unexpected error: {}", what),
        }
    }
}

impl Error for CommandBufferError {}
