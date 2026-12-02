use ash::vk::BufferUsageFlags;
use rhi::BufferUsage;

pub(crate) fn vulkan_buffer_usage(usage: BufferUsage) -> BufferUsageFlags {
    let mut flags = BufferUsageFlags::empty();

    if usage.storage {
        flags |= BufferUsageFlags::STORAGE_BUFFER;
    }

    flags
}
