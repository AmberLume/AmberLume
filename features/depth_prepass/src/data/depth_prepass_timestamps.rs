use bytemuck::{Pod, Zeroable};
use rhi::TimestampField;

#[repr(C)]
#[derive(Pod, Zeroable, Copy, Clone)]
pub(crate) struct DepthPrepassTimestamps {
    pub start: TimestampField,
    pub end: TimestampField,
}
