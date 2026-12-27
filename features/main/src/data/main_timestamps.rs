use bytemuck::{Pod, Zeroable};
use rhi::TimestampField;

#[repr(C)]
#[derive(Pod, Zeroable, Copy, Clone)]
pub(crate) struct MainTimestamps {
    pub start: TimestampField,
    pub end: TimestampField,
}
