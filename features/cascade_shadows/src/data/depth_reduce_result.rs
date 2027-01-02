use bytemuck::{Pod, Zeroable};

#[repr(C)]
#[derive(Pod, Zeroable, Copy, Clone)]
pub(crate) struct DepthReduceResult {
    pub farthest_depth_bits: u32,
}
