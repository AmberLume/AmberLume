use resource_residency::ResRef;
use std::sync::Arc;

#[derive(Clone)]
pub struct SubmeshConfig {
    pub material: Arc<ResRef>,

    pub index_offset: u32,
    pub index_count: u32,
    pub vertex_offset: u32,
    pub vertex_count: u32,
}
