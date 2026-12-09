use crate::buffer::vulkan_buffer::VulkanBuffer;
use utils::Duplicate;

pub(crate) struct AtomicWriteRequest {
    pub write: Box<dyn FnOnce(&VulkanBuffer, u64) + Send>,
    pub size: u64,

    pub destination: Duplicate<VulkanBuffer>,
    pub offset: u64,
}
