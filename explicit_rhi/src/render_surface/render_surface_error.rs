use std::error::Error;
use std::fmt::{self, Display, Formatter};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RenderSurfaceError {
    Unsupported(String),
    WindowInUse,
    OutOfMemory,
    Unexpected(String),
}

impl Display for RenderSurfaceError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unsupported(what) => write!(formatter, "Not supported: {}", what),
            Self::WindowInUse => write!(formatter, "The window is already in use"),
            Self::OutOfMemory => write!(formatter, "Out of memory"),
            Self::Unexpected(what) => write!(formatter, "Unexpected error: {}", what),
        }
    }
}

impl Error for RenderSurfaceError {}
