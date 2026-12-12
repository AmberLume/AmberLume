use bytemuck::{Pod, Zeroable};

#[repr(C)]
#[derive(Pod, Zeroable, Copy, Clone)]
pub(crate) struct EntityCommandsPushConstants {
    pub culling_view: u64,
    pub entities: u64,
    pub meshes: u64,
    pub submeshes: u64,
    pub submesh_bounds: u64,
    pub commands: u64,
    pub draw_count: u64,
    pub draw_submeshes: u64,

    pub entity_count: u32,
    pub draw_capacity: u32,
}
