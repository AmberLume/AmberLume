use crate::device::vulkan_device::VulkanDevice;
use crate::image::vulkan_image_usage::vulkan_image_usage;
use crate::render_surface::vulkan_window_render_surface::VulkanWindowRenderSurface;
use crate::swapchain::swapchain_config::SwapchainConfig;
use crate::swapchain::swapchain_image::SwapchainImage;
use crate::swapchain::vulkan_surface_format::vulkan_surface_format;
use crate::target::target_error::target_error;
use ash::vk::{Extent2D, SharingMode, SwapchainCreateInfoKHR, SwapchainKHR};
use logger::info;
use rhi::TargetError;
use utils::{Duplicate, Original};

pub(crate) struct VulkanSwapchain {
    pub handle: SwapchainKHR,

    pub images: Vec<Original<SwapchainImage>>,
}

impl VulkanSwapchain {
    pub fn create(
        old: Option<Self>,
        device: &Duplicate<VulkanDevice>,
        surface: &VulkanWindowRenderSurface,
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
            .image_usage(vulkan_image_usage(config.usage))
            .image_sharing_mode(SharingMode::EXCLUSIVE)
            .pre_transform(config.pre_transform)
            .composite_alpha(config.composite_alpha)
            .present_mode(config.present_mode)
            .clipped(true);

        let old_handle = old.map(|old| {
            for image in old.images {
                image.unwrap().destroy(device);
            }

            old.handle
        });

        if let Some(old_handle) = old_handle {
            create_info = create_info.old_swapchain(old_handle);
        }

        let handle = unsafe { device.swapchain_loader.create_swapchain(&create_info, None) };

        if let Some(old_handle) = old_handle {
            unsafe { device.swapchain_loader.destroy_swapchain(old_handle, None) };

            info!("Swapchain destroyed");
        }

        let handle = handle.map_err(target_error)?;

        let images = match unsafe { device.swapchain_loader.get_swapchain_images(handle) } {
            Ok(images) => images,
            Err(result) => {
                unsafe { device.swapchain_loader.destroy_swapchain(handle, None) };

                return Err(target_error(result));
            }
        };

        let mut swapchain_images = Vec::with_capacity(images.len());

        for (index, image) in images.into_iter().enumerate() {
            match SwapchainImage::create(device, image, &config, index) {
                Ok(swapchain_image) => swapchain_images.push(Original::create(swapchain_image)),
                Err(error) => {
                    for swapchain_image in swapchain_images {
                        swapchain_image.unwrap().destroy(device);
                    }

                    unsafe { device.swapchain_loader.destroy_swapchain(handle, None) };

                    return Err(error);
                }
            }
        }

        device.name(handle, "swapchain");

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

        unsafe { device.swapchain_loader.destroy_swapchain(self.handle, None) };

        info!("Swapchain destroyed");
    }
}
