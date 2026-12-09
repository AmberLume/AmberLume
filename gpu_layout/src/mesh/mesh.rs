use bytemuck::{Pod, Zeroable};

#[repr(C)]
#[derive(Pod, Zeroable, Copy, Clone, Debug)]
pub struct Mesh {
    pub submesh_offset: u32,
    pub submesh_count: u32,
}

impl Mesh {
    pub const DEFAULT_INDEX: u32 = 0;

    pub const EMPTY: Self = Self {
        submesh_offset: 0,
        submesh_count: 0,
    };

    pub fn create(submesh_offset: u32, submesh_count: u32) -> Self {
        Self {
            submesh_offset,
            submesh_count,
        }
    }
}
