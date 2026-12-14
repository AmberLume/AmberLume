use ash::vk::SamplerAddressMode;
use rhi::AddressMode;

pub(crate) fn vulkan_address_mode(address_mode: AddressMode) -> SamplerAddressMode {
    match address_mode {
        AddressMode::Repeat => SamplerAddressMode::REPEAT,
        AddressMode::MirroredRepeat => SamplerAddressMode::MIRRORED_REPEAT,
        AddressMode::ClampToEdge => SamplerAddressMode::CLAMP_TO_EDGE,
        AddressMode::ClampToBorder => SamplerAddressMode::CLAMP_TO_BORDER,
    }
}
