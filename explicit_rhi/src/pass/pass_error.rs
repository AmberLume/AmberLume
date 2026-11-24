use std::error::Error;
use std::fmt::{self, Display, Formatter};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PassError {
    AlreadyOpen,
    UndefinedLoad,
}

impl Display for PassError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::AlreadyOpen => write!(formatter, "A pass is already open in this command buffer"),
            Self::UndefinedLoad => write!(formatter, "The image to load has undefined contents"),
        }
    }
}

impl Error for PassError {}
