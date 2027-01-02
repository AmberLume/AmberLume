use bytemuck::{Pod, Zeroable};

#[repr(C)]
#[derive(Pod, Zeroable, Copy, Clone)]
pub(crate) struct VisibleSubmesh {
    pub entity_index: u32,
    pub submesh_index: u32,
    pub index_in_slot: u32,
    pub view_mask: u32,
}
