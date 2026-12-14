use ash::vk::SamplerMipmapMode;
use rhi::MipmapMode;

pub(crate) fn vulkan_mipmap_mode(mipmap_mode: MipmapMode) -> SamplerMipmapMode {
    match mipmap_mode {
        MipmapMode::Nearest => SamplerMipmapMode::NEAREST,
        MipmapMode::Linear => SamplerMipmapMode::LINEAR,
    }
}
