use crate::buffer::vulkan_buffer::VulkanBuffer;
use utils::Duplicate;

pub(crate) struct DirectStorageCopy {
    pub destination: Duplicate<VulkanBuffer>,
    pub destination_offset: u64,
    pub staging_offset: u64,
    pub size: u64,
}
