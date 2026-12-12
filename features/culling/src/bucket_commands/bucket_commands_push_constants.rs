use bytemuck::{Pod, Zeroable};

#[repr(C)]
#[derive(Pod, Zeroable, Copy, Clone)]
pub(crate) struct BucketCommandsPushConstants {
    pub culling_view: u64,
    pub entities: u64,
    pub meshes: u64,
    pub submeshes: u64,
    pub submesh_bounds: u64,
    pub commands: u64,
    pub visible_submeshes: u64,
    pub visible_count: u64,
    pub draw_submeshes: u64,

    pub entity_count: u32,
    pub command_count: u32,
    pub draw_capacity: u32,
    pub _pad0: u32,
}
