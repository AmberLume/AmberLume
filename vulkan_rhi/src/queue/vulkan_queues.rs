use crate::device::debug_utils::DebugUtils;
use crate::device::vulkan_physical_device::VulkanPhysicalDevice;
use crate::queue::vulkan_queue::VulkanQueue;
use ash::Device;
use explicit_rhi::DeviceError;

pub(crate) struct VulkanQueues {
    pub graphics: VulkanQueue,
}

impl VulkanQueues {
    pub fn create(
        device: &Device,
        debug_utils: Option<&DebugUtils>,
        physical_device: &VulkanPhysicalDevice,
    ) -> Result<Self, DeviceError> {
        let graphics = VulkanQueue::create(device, debug_utils, physical_device.queue_families.graphics, "graphics")?;

        Ok(Self { graphics })
    }

    pub fn destroy(self, device: &Device) {
        self.graphics.destroy(device);
    }
}
