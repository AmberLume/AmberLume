#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ResourceBufferLimits {
    pub meshes: u32,
    pub submeshes: u32,
    pub materials: u32,
    pub submesh_bounds: u32,
    pub indices: u32,
    pub vertices: u32,
    pub uvs: u32,
}
