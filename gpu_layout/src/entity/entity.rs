use bytemuck::{Pod, Zeroable};
use math::Mat4;

#[repr(C)]
#[derive(Pod, Zeroable, Copy, Clone, Debug)]
pub struct Entity {
    pub transform: Mat4,
    pub mesh_index: u32,
    _pad0: [u32; 3],
}

impl Entity {
    pub fn create(transform: Mat4, mesh_index: u32) -> Self {
        Self {
            transform,
            mesh_index,
            _pad0: [0; 3],
        }
    }
}
