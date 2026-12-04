use crate::buffer::vulkan_buffer::VulkanBuffer;
use utils::Duplicate;

pub(crate) struct DirectStorageRequest {
    pub destination: Duplicate<VulkanBuffer>,
    pub offset: u64,
    pub size: u64,

    pub sequence: u64,
    pub write: Box<dyn FnOnce(&VulkanBuffer, u64) + Send>,
}
