use bytemuck::{Pod, Zeroable};
use rhi::TimestampField;

#[repr(C)]
#[derive(Pod, Zeroable, Copy, Clone)]
pub(crate) struct CascadeShadowsTimestamps {
    pub start: TimestampField,
    pub end: TimestampField,
}
