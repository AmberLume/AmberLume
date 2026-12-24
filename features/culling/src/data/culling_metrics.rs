use bytemuck::{Pod, Zeroable};

#[repr(C)]
#[derive(Pod, Zeroable, Copy, Clone)]
pub(crate) struct CullingMetrics {
    pub rendered: u32,
    pub culled: u32,
}
