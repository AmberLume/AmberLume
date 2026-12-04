use stores::ResourceId;

pub(crate) struct Erasure {
    pub(crate) id: ResourceId,
    pub(crate) ready_frame: u64,
}
