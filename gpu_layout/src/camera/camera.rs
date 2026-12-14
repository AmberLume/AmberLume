use bytemuck::{Pod, Zeroable};
use math::{Mat4, Vec3};

#[repr(C)]
#[derive(Pod, Zeroable, Copy, Clone, Debug)]
pub struct Camera {
    pub view_projection: Mat4,

    pub position: Vec3,
    _pad0: u32,
}

impl Camera {
    pub fn create(view_projection: Mat4, position: Vec3) -> Self {
        Self {
            view_projection,

            position,
            _pad0: 0,
        }
    }
}
