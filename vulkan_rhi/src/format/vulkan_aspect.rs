use ash::vk::ImageAspectFlags;
use rhi::Format;

pub(crate) fn vulkan_aspect(format: Format) -> ImageAspectFlags {
    match format {
        Format::Bgra8UnormSrgb
        | Format::Rgba8UnormSrgb
        | Format::R8Unorm
        | Format::R16Float
        | Format::Rgba16Float
        | Format::Bc7Unorm
        | Format::Bc7Srgb
        | Format::Astc4x4Unorm
        | Format::Astc4x4Srgb => ImageAspectFlags::COLOR,
        Format::D16Unorm | Format::D32Float => ImageAspectFlags::DEPTH,
    }
}
