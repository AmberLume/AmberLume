use ash::vk;
use rhi::Format;

pub(crate) fn vulkan_format(format: Format) -> vk::Format {
    match format {
        Format::Bgra8UnormSrgb => vk::Format::B8G8R8A8_SRGB,
        Format::Rgba8UnormSrgb => vk::Format::R8G8B8A8_SRGB,
        Format::D32Float => vk::Format::D32_SFLOAT,
    }
}
