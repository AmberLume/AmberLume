use crate::device::physical_device_error::physical_device_error;
use crate::device::queue_families::QueueFamilies;
use crate::instance::rhi_error::rhi_error;
use crate::instance::vulkan_instance::VulkanInstance;
use crate::render_surface::vulkan_window_render_surface::VulkanWindowRenderSurface;
use crate::vulkan_rhi::VulkanRhi;
use ash::khr::{portability_subset, swapchain};
use ash::vk::{
    self, API_VERSION_1_3, ExtensionProperties, PhysicalDeviceFeatures2, PhysicalDeviceProperties,
    PhysicalDeviceType, PhysicalDeviceVulkan12Features,
};
use logger::info;
use rhi::{PhysicalDevice, PhysicalDeviceError, PhysicalDeviceKind, RhiError};
use std::ffi::CStr;
use utils::{Duplicate, Original};

pub struct VulkanPhysicalDevice {
    pub(crate) instance: Duplicate<VulkanInstance>,
    pub(crate) handle: vk::PhysicalDevice,

    name: String,
    kind: PhysicalDeviceKind,

    pub(crate) queue_families: QueueFamilies,
    pub(crate) extensions: Vec<&'static CStr>,
    pub(crate) draw_indirect_count: bool,
    pub(crate) texture_compression_bc: bool,
    pub(crate) texture_compression_astc_ldr: bool,
    pub(crate) timestamp_period: f32,
}

impl VulkanPhysicalDevice {
    pub(crate) const EXTENSIONS: [&'static CStr; 1] = [swapchain::NAME];

    pub(crate) fn enumerate(instance: &Original<VulkanInstance>) -> Result<Vec<Self>, RhiError> {
        let handles = unsafe { instance.instance.handle.enumerate_physical_devices() }.map_err(rhi_error)?;

        let mut physical_devices = Vec::with_capacity(handles.len());

        for handle in handles {
            let properties = unsafe { instance.instance.handle.get_physical_device_properties(handle) };
            let name = properties
                .device_name_as_c_str()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_default();
            let available = unsafe { instance.instance.handle.enumerate_device_extension_properties(handle) }
                .map_err(rhi_error)?;

            let Some(queue_families) = Self::check(instance, handle, &properties, &available, &name) else {
                continue;
            };

            let kind = match properties.device_type {
                PhysicalDeviceType::DISCRETE_GPU => PhysicalDeviceKind::Discrete,
                PhysicalDeviceType::INTEGRATED_GPU => PhysicalDeviceKind::Integrated,
                PhysicalDeviceType::VIRTUAL_GPU => PhysicalDeviceKind::Virtual,
                PhysicalDeviceType::CPU => PhysicalDeviceKind::Software,
                _ => PhysicalDeviceKind::Other,
            };

            let mut extensions = Vec::from(Self::EXTENSIONS);

            if available.iter().any(|extension| extension.extension_name_as_c_str() == Ok(portability_subset::NAME)) {
                extensions.push(portability_subset::NAME);
            }

            let mut features_1_2 = PhysicalDeviceVulkan12Features::default();
            let mut features = PhysicalDeviceFeatures2::default().push_next(&mut features_1_2);
            unsafe { instance.instance.handle.get_physical_device_features2(handle, &mut features) };

            let texture_compression_bc = features.features.texture_compression_bc == vk::TRUE;
            let texture_compression_astc_ldr = features.features.texture_compression_astc_ldr == vk::TRUE;

            info!("Physical device {} is suitable: {:?}, {:?}", name, kind, queue_families);

            physical_devices.push(Self {
                instance: instance.duplicate("physical device"),
                handle,

                name,
                kind,

                queue_families,
                extensions,
                draw_indirect_count: features_1_2.draw_indirect_count == vk::TRUE,
                texture_compression_bc,
                texture_compression_astc_ldr,
                timestamp_period: properties.limits.timestamp_period,
            });
        }

        Ok(physical_devices)
    }

    fn check(
        instance: &VulkanInstance,
        handle: vk::PhysicalDevice,
        properties: &PhysicalDeviceProperties,
        extensions: &[ExtensionProperties],
        name: &str,
    ) -> Option<QueueFamilies> {
        if properties.api_version < API_VERSION_1_3 {
            info!("Physical device {} is not suitable: Vulkan 1.3 is not supported", name);

            return None;
        }

        for extension in Self::EXTENSIONS {
            if !extensions.iter().any(|available| available.extension_name_as_c_str() == Ok(extension)) {
                info!("Physical device {} is not suitable: {:?} is not supported", name, extension);

                return None;
            }
        }

        let queue_families = QueueFamilies::find(instance, handle);

        if queue_families.is_none() {
            info!("Physical device {} is not suitable: no graphics queue family", name);
        }

        queue_families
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

    fn supports_draw_indirect_count(&self) -> bool {
        self.draw_indirect_count
    }
}
