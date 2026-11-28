use crate::device::physical_device_error::physical_device_error;
use crate::device::queue_families::QueueFamilies;
use crate::instance::explicit_rhi_error::explicit_rhi_error;
use crate::instance::vulkan_instance::VulkanInstance;
use crate::render_surface::vulkan_window_render_surface::VulkanWindowRenderSurface;
use crate::vulkan_rhi::VulkanRhi;
use ash::khr::swapchain;
use ash::vk::{self, API_VERSION_1_3, PhysicalDeviceProperties, PhysicalDeviceType};
use explicit_rhi::{ExplicitRhiError, PhysicalDevice, PhysicalDeviceError, PhysicalDeviceKind};
use logger::info;
use std::ffi::CStr;
use utils::{Duplicate, Original};

pub struct VulkanPhysicalDevice {
    pub(crate) instance: Duplicate<VulkanInstance>,
    pub(crate) handle: vk::PhysicalDevice,

    name: String,
    kind: PhysicalDeviceKind,

    pub(crate) queue_families: QueueFamilies,
}

impl VulkanPhysicalDevice {
    pub(crate) const EXTENSIONS: [&'static CStr; 1] = [swapchain::NAME];

    pub(crate) fn enumerate(instance: &Original<VulkanInstance>) -> Result<Vec<Self>, ExplicitRhiError> {
        let handles = unsafe { instance.instance.enumerate_physical_devices() }.map_err(explicit_rhi_error)?;

        let mut physical_devices = Vec::with_capacity(handles.len());

        for handle in handles {
            let properties = unsafe { instance.instance.get_physical_device_properties(handle) };
            let name = properties
                .device_name_as_c_str()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_default();

            let Some(queue_families) = Self::check(instance, handle, &properties, &name)? else {
                continue;
            };

            let kind = match properties.device_type {
                PhysicalDeviceType::DISCRETE_GPU => PhysicalDeviceKind::Discrete,
                PhysicalDeviceType::INTEGRATED_GPU => PhysicalDeviceKind::Integrated,
                PhysicalDeviceType::VIRTUAL_GPU => PhysicalDeviceKind::Virtual,
                PhysicalDeviceType::CPU => PhysicalDeviceKind::Software,
                _ => PhysicalDeviceKind::Other,
            };

            info!("Physical device {} is suitable: {:?}, {:?}", name, kind, queue_families);

            physical_devices.push(Self {
                instance: instance.duplicate("physical device"),
                handle,

                name,
                kind,

                queue_families,
            });
        }

        Ok(physical_devices)
    }

    fn check(
        instance: &VulkanInstance,
        handle: vk::PhysicalDevice,
        properties: &PhysicalDeviceProperties,
        name: &str,
    ) -> Result<Option<QueueFamilies>, ExplicitRhiError> {
        if properties.api_version < API_VERSION_1_3 {
            info!("Physical device {} is not suitable: Vulkan 1.3 is not supported", name);

            return Ok(None);
        }

        let extensions = unsafe { instance.instance.enumerate_device_extension_properties(handle) }
            .map_err(explicit_rhi_error)?;

        for extension in Self::EXTENSIONS {
            if !extensions.iter().any(|available| available.extension_name_as_c_str() == Ok(extension)) {
                info!("Physical device {} is not suitable: {:?} is not supported", name, extension);

                return Ok(None);
            }
        }

        let queue_families = QueueFamilies::find(instance, handle);

        if queue_families.is_none() {
            info!("Physical device {} is not suitable: no graphics queue family", name);
        }

        Ok(queue_families)
    }
}

impl PhysicalDevice<VulkanRhi> for VulkanPhysicalDevice {
    fn name(&self) -> &str {
        &self.name
    }

    fn kind(&self) -> PhysicalDeviceKind {
        self.kind
    }

    fn supports_surface(&self, surface: &VulkanWindowRenderSurface) -> Result<bool, PhysicalDeviceError> {
        let graphics = self.queue_families.graphics;

        unsafe {
            self.instance
                .surface_loader
                .get_physical_device_surface_support(self.handle, graphics, surface.handle)
        }
        .map_err(physical_device_error)
    }
}
