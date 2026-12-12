use bytemuck::{Pod, Zeroable};
use math::Vec2;

#[repr(C)]
#[derive(Pod, Zeroable, Copy, Clone, Debug)]
pub struct VertexUv {
    pub uv: Vec2,
}

impl VertexUv {
    pub fn new(uv: Vec2) -> Self {
        Self { uv }
    }
}
