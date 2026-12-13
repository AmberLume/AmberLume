use crate::bindless::index_allocator::IndexAllocator;

pub(crate) struct BindlessIndices {
    pub samplers: IndexAllocator,
    pub sampled_images: IndexAllocator,
    pub storage_images: IndexAllocator,
}
