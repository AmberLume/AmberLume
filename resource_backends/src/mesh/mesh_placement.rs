use crate::range_allocator::allocation::Allocation;
use stores::Resource;
use utils::Duplicate;

pub(crate) struct MeshPlacement {
    pub(crate) submeshes: Allocation,
    pub(crate) submesh_bounds: Allocation,
    pub(crate) indices: Allocation,
    pub(crate) vertices: Allocation,
    pub(crate) uvs: Allocation,

    pub(crate) materials: Vec<Duplicate<Resource>>,
}
