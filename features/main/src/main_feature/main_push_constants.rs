use bytemuck::{Pod, Zeroable};
use math::Mat4;
use static_size::static_size;

#[repr(C)]
#[derive(Pod, Zeroable, Copy, Clone)]
#[static_size(128)]
pub(crate) struct MainPushConstants {
    pub view_projection: Mat4,

    pub entities: u64,
    pub draw_submeshes: u64,
    pub positions: u64,
    pub normal_tangents: u64,

    pub _pad0: [u32; 8],
}
