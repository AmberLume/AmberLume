use bytemuck::{Pod, Zeroable};
use math::Mat4;

#[repr(C)]
#[derive(Pod, Zeroable, Copy, Clone, Debug)]
pub struct Camera {
    pub view_projection: Mat4,
}
