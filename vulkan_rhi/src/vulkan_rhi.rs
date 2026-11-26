use crate::command::vulkan_command_buffer::VulkanCommandBuffer;
use crate::device::vulkan_device::VulkanDevice;
use crate::device::vulkan_physical_device::VulkanPhysicalDevice;
use crate::frame::vulkan_frame::VulkanFrame;
use crate::frame::vulkan_frame_ring::VulkanFrameRing;
use crate::image::vulkan_image::VulkanImage;
use crate::instance::vulkan_instance::VulkanInstance;
use crate::pass::vulkan_pass::VulkanPass;
use crate::state::vulkan_resource_state_tracker::VulkanResourceStateTracker;
use crate::surface::vulkan_surface::VulkanSurface;
use crate::target::vulkan_target::VulkanTarget;
use crate::target::vulkan_target_image::VulkanTargetImage;
use explicit_rhi::{ExplicitRhi, ExplicitRhiError, ExplicitRhiSettings};
use std::sync::Arc;

pub struct VulkanRhi {
    pub(crate) instance: Arc<VulkanInstance>,
}

impl ExplicitRhi for VulkanRhi {
    type PhysicalDevice = VulkanPhysicalDevice;
    type Device = VulkanDevice;
    type ResourceStateTracker = VulkanResourceStateTracker;
    type Surface = VulkanSurface;
    type Target = VulkanTarget;
    type TargetImage = VulkanTargetImage;
    type Image = VulkanImage;
    type FrameRing = VulkanFrameRing;
    type Frame = VulkanFrame;
    type CommandBuffer = VulkanCommandBuffer;
    type Pass = VulkanPass;

    fn create(settings: ExplicitRhiSettings) -> Result<Self, ExplicitRhiError> {
        let instance = VulkanInstance::create(settings)?;

        Ok(Self {
            instance: Arc::new(instance),
        })
    }

    fn physical_devices(&self) -> Result<Vec<VulkanPhysicalDevice>, ExplicitRhiError> {
        VulkanPhysicalDevice::enumerate(&self.instance)
    }

    fn destroy(self) -> Result<(), ExplicitRhiError> {
        let instance = Arc::try_unwrap(self.instance).map_err(|_| ExplicitRhiError::InUse)?;

        instance.destroy();

        Ok(())
    }
}
