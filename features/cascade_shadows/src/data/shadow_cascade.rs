use bytemuck::{Pod, Zeroable};
use math::Mat4;

#[repr(C)]
#[derive(Pod, Zeroable, Copy, Clone)]
pub(crate) struct ShadowCascade {
    pub view_projection: Mat4,
    pub split: f32,
    pub world_radius: f32,
    _pad0: [u32; 2],
}
