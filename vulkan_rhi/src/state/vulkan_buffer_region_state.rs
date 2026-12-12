use crate::state::vulkan_buffer_state::VulkanBufferState;
use ash::vk::DeviceSize;

pub(crate) struct VulkanBufferRegionState {
    pub offset: DeviceSize,
    pub size: DeviceSize,
    pub state: VulkanBufferState,
}
