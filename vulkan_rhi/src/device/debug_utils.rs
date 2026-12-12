use ash::ext::debug_utils;
use ash::vk::{DebugUtilsObjectNameInfoEXT, Handle};
use crate::device::vulkan_physical_device::VulkanPhysicalDevice;
use ash::Device;
use logger::warn;
use std::ffi::CString;

pub(crate) struct DebugUtils {
    device: debug_utils::Device,
}

impl DebugUtils {
    pub fn create(physical_device: &VulkanPhysicalDevice, device: &Device) -> Self {
        let device = debug_utils::Device::new(&physical_device.instance.instance.handle, device);

        Self { device }
    }

    pub fn name<T: Handle>(&self, handle: T, name: &str) {
        let name = match CString::new(name) {
            Ok(name) => name,
            Err(error) => {
                warn!("Failed to name a handle {}: {}", name, error);

                return;
            }
        };

        let name_info = DebugUtilsObjectNameInfoEXT::default()
            .object_handle(handle)
            .object_name(&name);

        if let Err(error) = unsafe { self.device.set_debug_utils_object_name(&name_info) } {
            warn!("Failed to name a handle {:?}: {:?}", name, error);
        }
    }
}
