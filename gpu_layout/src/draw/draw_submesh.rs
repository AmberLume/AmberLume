use bytemuck::{Pod, Zeroable};

#[repr(C)]
#[derive(Pod, Zeroable, Copy, Clone, Debug)]
pub struct DrawSubmesh {
    pub entity_index: u32,
    pub submesh_index: u32,
    pub view_mask: u32,
}
