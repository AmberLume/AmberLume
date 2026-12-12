use crate::device::vulkan_device::VulkanDevice;
use crate::render_surface::vulkan_window_render_surface::VulkanWindowRenderSurface;
use crate::swapchain::swapchain_config::SwapchainConfig;
use crate::swapchain::swapchain_handle::SwapchainHandle;
use crate::swapchain::swapchain_image::SwapchainImage;
use logger::info;
use rhi::TargetError;
use rollback::rollback;
use utils::{Duplicate, Original};

pub(crate) struct VulkanSwapchain {
    pub handle: SwapchainHandle,

    pub images: Vec<Original<SwapchainImage>>,
}

impl VulkanSwapchain {
    #[rollback]
    pub fn create(
        old: Option<Self>,
        device: &Duplicate<VulkanDevice>,
        surface: &VulkanWindowRenderSurface,
        config: SwapchainConfig,
    ) -> Result<Self, TargetError> {
        let old_handle = old.map(|old| {
            for image in old.images {
                image.unwrap().destroy(device);
            }

            old.handle
        });

        let created = SwapchainHandle::create(device, surface, &config, old_handle.as_ref());

        if let Some(old_handle) = old_handle {
            old_handle.destroy(device);

            info!("Swapchain destroyed");
        }

        let handle = rollback!(created?, handle.destroy(device));

        let images = handle.images(device)?;

        let swapchain_images: Vec<Original<SwapchainImage>> = images.into_iter().enumerate().map(|(index, image)| {
            rollback!(
                Original::create(SwapchainImage::create(device, image, &config, index)?),
                |swapchain_image| swapchain_image.unwrap().destroy(device),
            )
        }).collect();

        info!(
            "Swapchain created: {}x{}, {:?}, {:?}, {:?}, {} images",
            config.extent.width,
            config.extent.height,
            config.present_format.format,
            config.present_format.color_space,
            config.present_mode,
            swapchain_images.len(),
        );

        Ok(Self {
            handle,

            images: swapchain_images,
        })
    }

    pub fn destroy(self, device: &VulkanDevice) {
        for image in self.images {
            image.unwrap().destroy(device);
        }

        self.handle.destroy(device);

        info!("Swapchain destroyed");
    }
}
