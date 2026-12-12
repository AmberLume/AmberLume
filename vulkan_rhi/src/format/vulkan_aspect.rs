use ash::vk::ImageAspectFlags;
use rhi::Format;

pub(crate) fn vulkan_aspect(format: Format) -> ImageAspectFlags {
    match format {
        Format::Bgra8UnormSrgb | Format::Rgba8UnormSrgb => ImageAspectFlags::COLOR,
        Format::D32Float => ImageAspectFlags::DEPTH,
    }
}
