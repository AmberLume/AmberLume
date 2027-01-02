use ash::vk;
use rhi::Format;

pub(crate) fn vulkan_format(format: Format) -> vk::Format {
    match format {
        Format::Bgra8UnormSrgb => vk::Format::B8G8R8A8_SRGB,
        Format::Rgba8UnormSrgb => vk::Format::R8G8B8A8_SRGB,
        Format::R8Unorm => vk::Format::R8_UNORM,
        Format::R16Float => vk::Format::R16_SFLOAT,
        Format::Rgba16Float => vk::Format::R16G16B16A16_SFLOAT,
        Format::D16Unorm => vk::Format::D16_UNORM,
        Format::D32Float => vk::Format::D32_SFLOAT,
        Format::Bc7Unorm => vk::Format::BC7_UNORM_BLOCK,
        Format::Bc7Srgb => vk::Format::BC7_SRGB_BLOCK,
        Format::Astc4x4Unorm => vk::Format::ASTC_4X4_UNORM_BLOCK,
        Format::Astc4x4Srgb => vk::Format::ASTC_4X4_SRGB_BLOCK,
    }
}
