use crate::instance::vulkan_instance::VulkanInstance;
use crate::surface::surface_error::surface_error;
use crate::vulkan_rhi::VulkanRhi;
use ash::vk::SurfaceKHR;
use ash_window::{create_surface, enumerate_required_extensions};
use explicit_rhi::{Extent2D, Surface, SurfaceError, Window};
use logger::info;
use std::ffi::CStr;
use utils::Duplicate;

pub struct VulkanSurface {
    pub(crate) instance: Duplicate<VulkanInstance>,
    pub(crate) handle: SurfaceKHR,

    pub(crate) size: Extent2D,
}

impl Surface<VulkanRhi> for VulkanSurface {
    fn create(rhi: &VulkanRhi, window: Window) -> Result<Self, SurfaceError> {
        let instance = &rhi.instance;

        let required = enumerate_required_extensions(window.display).map_err(surface_error)?;

        for &name in required {
            let name = unsafe { CStr::from_ptr(name) };

            if !instance.extensions.contains(&name) {
                return Err(SurfaceError::Unsupported(format!("{:?} is not available", name)));
            }
        }

        let handle = unsafe {
            create_surface(
                &instance.entry,
                &instance.instance,
                window.display,
                window.window,
                None,
            )
        }
        .map_err(surface_error)?;

        info!("Surface created");

        Ok(Self {
            instance: instance.duplicate("surface"),
            handle,

            size: window.size,
        })
    }

    fn destroy(self) {
        unsafe { self.instance.surface_loader.destroy_surface(self.handle, None) };

        info!("Surface destroyed");
    }
}
