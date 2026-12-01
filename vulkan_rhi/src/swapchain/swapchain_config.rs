use crate::device::vulkan_physical_device::VulkanPhysicalDevice;
use crate::render_surface::vulkan_window_render_surface::VulkanWindowRenderSurface;
use crate::swapchain::surface_composite_alpha::SurfaceCompositeAlpha;
use crate::swapchain::surface_extent::SurfaceExtent;
use crate::swapchain::surface_format::SurfaceFormat;
use crate::swapchain::surface_image_count::SurfaceImageCount;
use crate::swapchain::surface_image_usage::SurfaceImageUsage;
use crate::swapchain::surface_present_mode::SurfacePresentMode;
use crate::target::target_error::target_error;
use ash::vk::{
    CompositeAlphaFlagsKHR, ImageUsageFlags, PresentModeKHR, SurfaceTransformFlagsKHR,
};
use explicit_rhi::{PresentFormat, PresentSettings, RenderSurface, TargetError};
use math::Extent2D;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct SwapchainConfig {
    pub present_format: PresentFormat,
    pub present_mode: PresentModeKHR,
    pub composite_alpha: CompositeAlphaFlagsKHR,

    pub extent: Extent2D,
    pub image_count: u32,
    pub usage: ImageUsageFlags,
    pub pre_transform: SurfaceTransformFlagsKHR,
}

impl SwapchainConfig {
    pub fn select(
        surface: &VulkanWindowRenderSurface,
        physical_device: &VulkanPhysicalDevice,
        settings: &PresentSettings,
    ) -> Result<Self, TargetError> {
        let capabilities = unsafe {
            surface
                .instance
                .surface_loader
                .get_physical_device_surface_capabilities(physical_device.handle, surface.handle)
        }
        .map_err(target_error)?;

        let present_format = SurfaceFormat::select(surface, physical_device, &settings.formats)?;
        let present_mode = SurfacePresentMode::select(surface, physical_device, &settings.present_modes)?;
        let composite_alpha = SurfaceCompositeAlpha::select(&capabilities, &settings.composite_alphas)?;

        let extent = SurfaceExtent::select(&capabilities, surface.size());
        let image_count = SurfaceImageCount::select(&capabilities, settings.image_count);
        let usage = SurfaceImageUsage::select(&capabilities, settings.usage)?;
        let pre_transform = capabilities.current_transform;

        Ok(Self {
            present_format,
            present_mode,
            composite_alpha,

            extent,
            image_count,
            usage,
            pre_transform,
        })
    }
}
