use crate::state::vulkan_buffer_state::VulkanBufferState;
use rhi::BufferAccess;

pub(crate) fn vulkan_buffer_state(access: BufferAccess) -> VulkanBufferState {
    match access {
        BufferAccess::ComputeRead => VulkanBufferState::COMPUTE_READ,
        BufferAccess::ComputeWrite => VulkanBufferState::COMPUTE_WRITE,
        BufferAccess::GraphicsRead => VulkanBufferState::GRAPHICS_READ,
        BufferAccess::IndirectRead => VulkanBufferState::INDIRECT_READ,
        BufferAccess::IndexRead => VulkanBufferState::INDEX_READ,
        BufferAccess::HostRead => VulkanBufferState::HOST_READ,
    }
}
