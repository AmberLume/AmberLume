use ash::vk::CullModeFlags;
use rhi::CullMode;

pub(crate) fn vulkan_cull_mode(cull_mode: CullMode) -> CullModeFlags {
    match cull_mode {
        CullMode::None => CullModeFlags::NONE,
        CullMode::Front => CullModeFlags::FRONT,
        CullMode::Back => CullModeFlags::BACK,
    }
}
