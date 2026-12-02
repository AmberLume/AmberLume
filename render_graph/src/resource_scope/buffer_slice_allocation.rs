#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct BufferSliceAllocation {
    pub offset: u64,
    pub size: u64,
}
