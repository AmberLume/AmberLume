use crate::device::vulkan_physical_device::VulkanPhysicalDevice;
use crate::render_surface::vulkan_window_render_surface::VulkanWindowRenderSurface;
use crate::swapchain::vulkan_present_mode::vulkan_present_mode;
use crate::target::target_error::target_error;
use ash::vk::PresentModeKHR;
use explicit_rhi::{PresentMode, TargetError};

pub(crate) struct SurfacePresentMode;

impl SurfacePresentMode {
    pub fn select(
        surface: &VulkanWindowRenderSurface,
        physical_device: &VulkanPhysicalDevice,
        present_modes: &[PresentMode],
    ) -> Result<PresentModeKHR, TargetError> {
        let supported = unsafe {
            surface
                .instance
                .surface_loader
                .get_physical_device_surface_present_modes(physical_device.handle, surface.handle)
        }
        .map_err(target_error)?;

        present_modes
            .iter()
            .map(|&present_mode| vulkan_present_mode(present_mode))
            .find(|present_mode| supported.contains(present_mode))
            .ok_or_else(|| {
                TargetError::Unsupported(format!(
                    "none of the present modes {:?}, supported: {:?}",
                    present_modes, supported
                ))
            })
    }
}
