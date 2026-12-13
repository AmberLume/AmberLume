use crate::buffer::vulkan_buffer::VulkanBuffer;
use utils::Duplicate;

pub(crate) struct AtomicWriteRequest {
    pub data: Box<dyn AsRef<[u8]> + Send>,

    pub destination: Duplicate<VulkanBuffer>,
    pub offset: u64,
}
