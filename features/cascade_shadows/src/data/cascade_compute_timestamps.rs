use bytemuck::{Pod, Zeroable};
use rhi::TimestampField;

#[repr(C)]
#[derive(Pod, Zeroable, Copy, Clone)]
pub(crate) struct CascadeComputeTimestamps {
    pub start: TimestampField,
    pub end: TimestampField,
}
