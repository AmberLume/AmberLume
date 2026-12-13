use crate::buffer::vulkan_buffer::VulkanBuffer;
use crate::image::vulkan_image::VulkanImage;
use std::ops::Range;
use utils::Duplicate;

pub(crate) enum DirectStorageDestination {
    Buffer {
        buffer: Duplicate<VulkanBuffer>,
        offset: u64,
    },
    Image {
        image: Duplicate<VulkanImage>,
        mip_level: u32,
        rows: Range<u32>,
    },
}
