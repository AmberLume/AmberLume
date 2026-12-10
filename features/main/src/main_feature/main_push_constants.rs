use bytemuck::{Pod, Zeroable};
use math::Mat4;

#[repr(C)]
#[derive(Pod, Zeroable, Copy, Clone)]
pub(crate) struct MainPushConstants {
    pub view_projection: Mat4,

    pub entities: u64,
    pub draw_submeshes: u64,
    pub positions: u64,
    pub normal_tangents: u64,
}
