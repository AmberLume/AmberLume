use crate::range_allocator::allocation::Allocation;

pub(crate) struct MeshPlacement {
    pub(crate) submeshes: Allocation,
    pub(crate) submesh_bounds: Allocation,
    pub(crate) indices: Allocation,
    pub(crate) vertices: Allocation,
    pub(crate) uvs: Allocation,
}
