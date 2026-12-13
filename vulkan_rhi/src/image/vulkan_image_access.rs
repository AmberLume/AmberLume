use crate::state::vulkan_image_state::VulkanImageState;
use rhi::ImageAccess;

pub(crate) fn vulkan_image_access(access: ImageAccess) -> VulkanImageState {
    match access {
        ImageAccess::GraphicsRead => VulkanImageState::GRAPHICS_SAMPLED,
        ImageAccess::ComputeRead => VulkanImageState::COMPUTE_SAMPLED,
        ImageAccess::ComputeWrite => VulkanImageState::COMPUTE_STORAGE,
    }
}
