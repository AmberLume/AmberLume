use crate::device::vulkan_device::VulkanDevice;
use crate::image::image_view_description::ImageViewDescription;
use crate::image::vulkan_image::VulkanImage;
use crate::state::vulkan_image_state::VulkanImageState;
use crate::swapchain::swapchain_config::SwapchainConfig;
use crate::target::target_error::target_error;
use ash::vk::{self, ImageViewType, Semaphore, SemaphoreCreateInfo};
use rhi::{Image, ImageDescription, TargetError};
use utils::{Duplicate, Original};

pub(crate) struct SwapchainImage {
    pub image: Original<VulkanImage>,
    pub present_semaphore: Semaphore,
}

impl SwapchainImage {
    pub fn create(
        device: &Duplicate<VulkanDevice>,
        handle: vk::Image,
        config: &SwapchainConfig,
        index: usize,
    ) -> Result<Self, TargetError> {
        let name = format!("swapchain image {}", index);
        let description = ImageDescription {
            format: config.present_format.format,
            extent: config.extent,
            usage: config.usage,
            mip_levels: 1,
            array_layers: 1,
        };
        let view_description = ImageViewDescription {
            view_type: ImageViewType::TYPE_2D,
        };
        let image = VulkanImage::create_from_handle(
            device.duplicate("swapchain image"),
            handle, 
            description, 
            view_description,
            &name,
        ).map_err(target_error)?;

        device.resource_state_tracker.register_image(&image, VulkanImageState::UNDEFINED);

        let present_semaphore = match unsafe {
            device.handle.create_semaphore(&SemaphoreCreateInfo::default(), None)
        } {
            Ok(present_semaphore) => present_semaphore,
            Err(result) => {
                image.destroy();

                return Err(target_error(result));
            }
        };

        device.name(present_semaphore, &format!("present semaphore {}", index));

        Ok(Self {
            image: Original::create(image),
            present_semaphore,
        })
    }

    pub fn destroy(self, device: &VulkanDevice) {
        unsafe { device.handle.destroy_semaphore(self.present_semaphore, None) };

        self.image.unwrap().destroy();
    }
}
