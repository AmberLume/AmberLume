use bytemuck::{Pod, Zeroable};
use math::{Mat4, Vec3};

#[repr(C)]
#[derive(Pod, Zeroable, Copy, Clone, Debug)]
pub struct Camera {
    pub view_projection: Mat4,
    pub inverse_view_projection: Mat4,

    pub position: Vec3,
    pub near: f32,

    pub far: f32,
    _pad0: [u32; 3],
}

impl Camera {
    pub fn create(view_projection: Mat4, position: Vec3, near: f32, far: f32) -> Self {
        Self {
            view_projection,
            inverse_view_projection: view_projection.inverse(),

            position,
            near,

            far,
            _pad0: [0; 3],
        }
    }
}
