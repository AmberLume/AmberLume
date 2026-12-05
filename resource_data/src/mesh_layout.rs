use crate::resource_key::ResourceKey;
use bytemuck::{Pod, Zeroable};

#[repr(C)]
#[derive(Pod, Zeroable, Clone, Copy, Debug, PartialEq)]
pub struct MeshLayout {
    pub skeleton: ResourceKey,

    pub bounds: [f32; 6],

    pub submesh_count: u32,
    pub index_count: u32,
    pub vertex_count: u32,
    pub binding_count: u32,

    pub submeshes_offset: u32,
    pub submesh_bounds_offset: u32,
    pub indices_offset: u32,
    pub positions_offset: u32,
    pub normal_tangents_offset: u32,
    pub uvs_offset: u32,
    pub vertex_skins_offset: u32,
    pub bindings_offset: u32,
}
