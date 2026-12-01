use crate::instance::vulkan_instance::VulkanInstance;
use crate::render_surface::render_surface_error::render_surface_error;
use crate::vulkan_rhi::VulkanRhi;
use ash::vk::SurfaceKHR;
use ash_window::{create_surface, enumerate_required_extensions};
use explicit_rhi::{RenderSurface, RenderSurfaceError};
use logger::info;
use math::Extent2D;
use std::ffi::CStr;
use surface::WindowSurface;
use utils::{Duplicate, Original};

pub struct VulkanWindowRenderSurface {
    pub(crate) instance: Duplicate<VulkanInstance>,
    pub(crate) handle: SurfaceKHR,

    size: Extent2D,
}

impl VulkanWindowRenderSurface {
    pub(crate) fn create(instance: &Original<VulkanInstance>, surface: &WindowSurface) -> Result<Self, RenderSurfaceError> {
        let required = enumerate_required_extensions(surface.display).map_err(render_surface_error)?;

        for &name in required {
            let name = unsafe { CStr::from_ptr(name) };

            if !instance.extensions.contains(&name) {
                return Err(RenderSurfaceError::Unsupported(format!("{:?} is not available", name)));
            }
        }

        let handle = unsafe {
            create_surface(
                &instance.entry,
                &instance.instance,
                surface.display,
                surface.window,
                None,
            )
        }
        .map_err(render_surface_error)?;

        info!("Surface created");

        Ok(Self {
            instance: instance.duplicate("surface"),
            handle,

            size: surface.size,
        })
    }
}

impl RenderSurface<VulkanRhi> for VulkanWindowRenderSurface {
    fn size(&self) -> Extent2D {
        self.size
    }

    fn resize(&mut self, size: Extent2D) {
        self.size = size;
    }

    fn destroy(self) {
        unsafe { self.instance.surface_loader.destroy_surface(self.handle, None) };

        info!("Surface destroyed");
    }
}
