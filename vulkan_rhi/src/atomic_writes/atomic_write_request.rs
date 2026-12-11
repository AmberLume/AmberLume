use crate::buffer::staging_write::StagingWrite;
use crate::buffer::vulkan_buffer::VulkanBuffer;
use utils::Duplicate;

pub(crate) struct AtomicWriteRequest {
    pub write: StagingWrite,
    pub size: u64,

    pub destination: Duplicate<VulkanBuffer>,
    pub offset: u64,
}
