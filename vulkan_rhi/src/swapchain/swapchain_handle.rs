use crate::device::vulkan_device::VulkanDevice;
use crate::image::vulkan_image_usage::vulkan_image_usage;
use crate::render_surface::vulkan_window_render_surface::VulkanWindowRenderSurface;
use crate::swapchain::swapchain_config::SwapchainConfig;
use crate::swapchain::vulkan_surface_format::vulkan_surface_format;
use crate::target::target_error::target_error;
use ash::vk::{Extent2D, Image, SharingMode, SwapchainCreateInfoKHR, SwapchainKHR};
use rhi::TargetError;

pub struct SwapchainHandle {
    pub(crate) handle: SwapchainKHR,
}

impl SwapchainHandle {
    pub(crate) fn create(
        device: &VulkanDevice,
        surface: &VulkanWindowRenderSurface,
        config: &SwapchainConfig,
        old: Option<&SwapchainHandle>,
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

        if let Some(old) = old {
            create_info = create_info.old_swapchain(old.handle);
        }

        let handle = unsafe { device.swapchain_loader.create_swapchain(&create_info, None) }
            .map_err(target_error)?;

        device.name(handle, "swapchain");

        Ok(Self { handle })
    }

    pub(crate) fn images(&self, device: &VulkanDevice) -> Result<Vec<Image>, TargetError> {
        unsafe { device.swapchain_loader.get_swapchain_images(self.handle) }.map_err(target_error)
    }

    pub(crate) fn destroy(self, device: &VulkanDevice) {
        unsafe { device.swapchain_loader.destroy_swapchain(self.handle, None) };
    }
}
