use bytemuck::{Pod, Zeroable};

#[repr(C)]
#[derive(Pod, Zeroable, Clone, Copy, Debug, PartialEq)]
pub struct IndexEntry {
    pub key: u64,
    pub offset: u64,
    pub size: u64,
}
