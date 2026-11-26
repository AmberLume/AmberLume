use crate::format::vulkan_format::vulkan_format;
use ash::vk::{ColorSpaceKHR, SurfaceFormatKHR};
use explicit_rhi::{ColorSpace, PresentFormat};

pub(crate) fn vulkan_surface_format(format: PresentFormat) -> SurfaceFormatKHR {
    let color_space = match format.color_space {
        ColorSpace::SrgbNonlinear => ColorSpaceKHR::SRGB_NONLINEAR,
    };

    SurfaceFormatKHR {
        format: vulkan_format(format.format),
        color_space,
    }
}
