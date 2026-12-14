use bytemuck::{Pod, Zeroable};
use static_size::static_size;

#[repr(C)]
#[derive(Pod, Zeroable, Copy, Clone)]
#[static_size(128)]
pub(crate) struct MainPushConstants {
    pub camera: u64,
    pub scene: u64,

    pub entities: u64,
    pub draw_submeshes: u64,
    pub submeshes: u64,
    pub materials: u64,
    pub positions: u64,
    pub normal_tangents: u64,
    pub uvs: u64,

    pub sampler: u32,

    pub _pad0: [u32; 13],
}
