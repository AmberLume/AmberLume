use ash::vk::ShaderStageFlags;
use rhi::ShaderStage;

pub(crate) fn vulkan_shader_stage(stage: ShaderStage) -> ShaderStageFlags {
    match stage {
        ShaderStage::Vertex => ShaderStageFlags::VERTEX,
        ShaderStage::Fragment => ShaderStageFlags::FRAGMENT,
    }
}
