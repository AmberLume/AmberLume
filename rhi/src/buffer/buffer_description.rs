use crate::buffer::buffer_usage::BufferUsage;
use crate::buffer::memory_location::MemoryLocation;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BufferDescription {
    pub size: u64,
    pub usage: BufferUsage,
    pub location: MemoryLocation,
}
