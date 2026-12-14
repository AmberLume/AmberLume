use ash::vk::ImageUsageFlags;
use rhi::ImageUsage;

pub(crate) fn vulkan_image_usage(usage: ImageUsage) -> ImageUsageFlags {
    let mut flags = ImageUsageFlags::empty();

    if usage.color_attachment {
        flags |= ImageUsageFlags::COLOR_ATTACHMENT;
    }

    if usage.depth_attachment {
        flags |= ImageUsageFlags::DEPTH_STENCIL_ATTACHMENT;
    }

    if usage.copy_destination {
        flags |= ImageUsageFlags::TRANSFER_DST;
    }

    if usage.upload {
        flags |= ImageUsageFlags::TRANSFER_DST;
    }

    if usage.sampled {
        flags |= ImageUsageFlags::SAMPLED;
    }

    if usage.storage {
        flags |= ImageUsageFlags::STORAGE;
    }

    flags
}
