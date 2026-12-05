use std::error::Error;
use std::fmt::{self, Display, Formatter};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StoreError {
    OutOfIndices,
    LoadFailed,
}

impl Display for StoreError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::OutOfIndices => write!(formatter, "Out of resource indices"),
            Self::LoadFailed => write!(formatter, "The resource failed to load"),
        }
    }
}

impl Error for StoreError {}
