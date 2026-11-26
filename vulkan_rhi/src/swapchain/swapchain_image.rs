use crate::device::vulkan_device::VulkanDevice;
use crate::image::vulkan_image::VulkanImage;
use crate::swapchain::swapchain_config::SwapchainConfig;
use crate::target::target_error::target_error;
use ash::vk::{Image, Semaphore, SemaphoreCreateInfo};
use explicit_rhi::{ImageState, ResourceStateTracker, TargetError};

pub(crate) struct SwapchainImage {
    pub image: VulkanImage,
    pub present_semaphore: Semaphore,
}

impl SwapchainImage {
    pub fn create(
        device: &VulkanDevice,
        handle: Image,
        config: &SwapchainConfig,
        index: usize,
    ) -> Result<Self, TargetError> {
        let name = format!("swapchain image {}", index);
        let image = VulkanImage::wrap(device, handle, config, &name).map_err(target_error)?;

        let present_semaphore = match unsafe { device.handle.create_semaphore(&SemaphoreCreateInfo::default(), None) } {
            Ok(present_semaphore) => present_semaphore,
            Err(result) => {
                image.destroy(device);

                return Err(target_error(result));
            }
        };

        device.name(present_semaphore, &format!("present semaphore {}", index));

        device.resource_state_tracker.register(&image, ImageState::Undefined);

        Ok(Self {
            image,
            present_semaphore,
        })
    }

    pub fn destroy(self, device: &VulkanDevice) {
        unsafe { device.handle.destroy_semaphore(self.present_semaphore, None) };

        self.image.destroy(device);
    }
}
