use crate::buffer::vulkan_buffer::VulkanBuffer;
use crate::direct_storage::direct_storage_destination::DirectStorageDestination;

pub(crate) struct DirectStorageRequest {
    pub write: Box<dyn FnOnce(&VulkanBuffer, u64) + Send>,
    pub size: u64,

    pub destination: DirectStorageDestination,

    pub sequence: u64,
}
