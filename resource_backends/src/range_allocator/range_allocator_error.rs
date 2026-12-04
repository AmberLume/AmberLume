use std::error::Error;
use std::fmt::{self, Display, Formatter};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RangeAllocatorError {
    ZeroSize,
    OutOfSpace,
}

impl Display for RangeAllocatorError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::ZeroSize => write!(formatter, "A range of zero size can't be allocated"),
            Self::OutOfSpace => write!(formatter, "No free range is large enough"),
        }
    }
}

impl Error for RangeAllocatorError {}
