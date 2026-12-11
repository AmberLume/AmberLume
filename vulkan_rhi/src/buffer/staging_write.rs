use crate::buffer::vulkan_buffer::VulkanBuffer;

pub(crate) type StagingWrite = Box<dyn FnOnce(&VulkanBuffer, u64) + Send>;
