use ash::vk::BufferUsageFlags;
use rhi::BufferUsage;

pub(crate) fn vulkan_buffer_usage(usage: BufferUsage) -> BufferUsageFlags {
    let mut flags = BufferUsageFlags::empty();

    if usage.storage {
        flags |= BufferUsageFlags::STORAGE_BUFFER;
    }

    if usage.index {
        flags |= BufferUsageFlags::INDEX_BUFFER;
    }

    if usage.indirect {
        flags |= BufferUsageFlags::INDIRECT_BUFFER;
    }

    if usage.copy_source {
        flags |= BufferUsageFlags::TRANSFER_SRC;
    }

    if usage.copy_destination {
        flags |= BufferUsageFlags::TRANSFER_DST;
    }

    flags
}
