use crate::buffer::vulkan_buffer::VulkanBuffer;
use crate::image::vulkan_image::VulkanImage;
use utils::Duplicate;

pub(crate) enum DirectStorageDestination {
    Buffer {
        buffer: Duplicate<VulkanBuffer>,
        offset: u64,
    },
    Image {
        image: Duplicate<VulkanImage>,
        mip_level: u32,
    },
}
