use crate::device::debug_utils::DebugUtils;
use crate::device::device_error::device_error;
use ash::Device;
use ash::vk::{Semaphore, SemaphoreCreateInfo};
use rhi::DeviceError;

pub struct BinarySemaphore {
    pub(crate) handle: Semaphore,
}

impl BinarySemaphore {
    pub(crate) fn create(
        device: &Device,
        debug_utils: Option<&DebugUtils>,
        label: &str,
    ) -> Result<Self, DeviceError> {
        let create_info = SemaphoreCreateInfo::default();

        let handle = unsafe { device.create_semaphore(&create_info, None) }
            .map_err(device_error)?;

        if let Some(debug_utils) = debug_utils {
            debug_utils.name(handle, label);
        }

        Ok(Self { handle })
    }

    pub(crate) fn destroy(self, device: &Device) {
        unsafe { device.destroy_semaphore(self.handle, None) };
    }
}
