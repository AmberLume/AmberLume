use crate::device::vulkan_physical_device::VulkanPhysicalDevice;
use crate::render_surface::vulkan_window_render_surface::VulkanWindowRenderSurface;
use crate::swapchain::vulkan_surface_format::vulkan_surface_format;
use crate::target::target_error::target_error;
use explicit_rhi::{PresentFormat, TargetError};

pub(crate) struct SurfaceFormat;

impl SurfaceFormat {
    pub fn select(
        surface: &VulkanWindowRenderSurface,
        physical_device: &VulkanPhysicalDevice,
        formats: &[PresentFormat],
    ) -> Result<PresentFormat, TargetError> {
        let supported = unsafe {
            surface
                .instance
                .surface_loader
                .get_physical_device_surface_formats(physical_device.handle, surface.handle)
        }
        .map_err(target_error)?;

        formats
            .iter()
            .copied()
            .find(|&format| supported.contains(&vulkan_surface_format(format)))
            .ok_or_else(|| {
                TargetError::Unsupported(format!("none of the formats {:?}, supported: {:?}", formats, supported))
            })
    }
}
