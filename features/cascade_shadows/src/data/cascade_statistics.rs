use bytemuck::{Pod, Zeroable};

#[repr(C)]
#[derive(Pod, Zeroable, Copy, Clone)]
pub(crate) struct CascadeStatistics {
    pub range_start: f32,
    pub range_end: f32,
    pub world_radius: f32,
    pub z_max: f32,
}
