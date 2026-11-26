use crate::device::vulkan_device::VulkanDevice;
use crate::surface::vulkan_surface::VulkanSurface;
use crate::swapchain::swapchain_config::SwapchainConfig;
use crate::swapchain::swapchain_image::SwapchainImage;
use crate::swapchain::vulkan_surface_format::vulkan_surface_format;
use crate::target::target_error::target_error;
use ash::vk::{Extent2D, SharingMode, SwapchainCreateInfoKHR, SwapchainKHR};
use explicit_rhi::TargetError;
use logger::{info, warn};
use std::sync::Arc;

pub(crate) struct VulkanSwapchain {
    pub swapchain: SwapchainKHR,

    pub images: Vec<Arc<SwapchainImage>>,
}

impl VulkanSwapchain {
    pub fn create(
        old: Option<&Self>,
        device: &VulkanDevice,
        surface: &VulkanSurface,
        config: SwapchainConfig,
    ) -> Result<Self, TargetError> {
        let surface_format = vulkan_surface_format(config.present_format);

        let mut create_info = SwapchainCreateInfoKHR::default()
            .surface(surface.handle)
            .min_image_count(config.image_count)
            .image_format(surface_format.format)
            .image_color_space(surface_format.color_space)
            .image_extent(Extent2D {
                width: config.extent.width,
                height: config.extent.height,
            })
            .image_array_layers(1)
            .image_usage(config.usage)
            .image_sharing_mode(SharingMode::EXCLUSIVE)
            .pre_transform(config.pre_transform)
            .composite_alpha(config.composite_alpha)
            .present_mode(config.present_mode)
            .clipped(true);

        if let Some(old) = old {
            create_info = create_info.old_swapchain(old.swapchain);
        }

        let swapchain = unsafe { device.swapchain_loader.create_swapchain(&create_info, None) }
            .map_err(target_error)?;

        let images = match unsafe { device.swapchain_loader.get_swapchain_images(swapchain) } {
            Ok(images) => images,
            Err(result) => {
                unsafe { device.swapchain_loader.destroy_swapchain(swapchain, None) };

                return Err(target_error(result));
            }
        };

        let mut swapchain_images = Vec::with_capacity(images.len());

        for (index, image) in images.into_iter().enumerate() {
            match SwapchainImage::create(device, image, &config, index) {
                Ok(swapchain_image) => swapchain_images.push(swapchain_image),
                Err(error) => {
                    for swapchain_image in swapchain_images {
                        swapchain_image.destroy(device);
                    }

                    unsafe { device.swapchain_loader.destroy_swapchain(swapchain, None) };

                    return Err(error);
                }
            }
        }

        device.name(swapchain, "swapchain");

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
            swapchain,

            images: swapchain_images.into_iter().map(Arc::new).collect(),
        })
    }

    pub fn destroy(self, device: &VulkanDevice) {
        for image in self.images {
            match Arc::try_unwrap(image) {
                Ok(image) => image.destroy(device),
                Err(_) => warn!("A swapchain image is still held by a target image and is not destroyed"),
            }
        }

        unsafe { device.swapchain_loader.destroy_swapchain(self.swapchain, None) };

        info!("Swapchain destroyed");
    }
}
