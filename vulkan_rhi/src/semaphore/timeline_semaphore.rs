use crate::device::debug_utils::DebugUtils;
use crate::device::device_error::device_error;
use ash::Device;
use ash::prelude::VkResult;
use ash::vk::{
    Semaphore, SemaphoreCreateInfo, SemaphoreSignalInfo, SemaphoreType, SemaphoreTypeCreateInfo,
    SemaphoreWaitInfo,
};
use rhi::DeviceError;

pub struct TimelineSemaphore {
    pub(crate) handle: Semaphore,
}

impl TimelineSemaphore {
    pub(crate) fn create(
        device: &Device,
        debug_utils: Option<&DebugUtils>,
        label: &str,
    ) -> Result<Self, DeviceError> {
        let mut type_create_info = SemaphoreTypeCreateInfo::default()
            .semaphore_type(SemaphoreType::TIMELINE)
            .initial_value(0);
        let create_info = SemaphoreCreateInfo::default().push_next(&mut type_create_info);

        let handle =
            unsafe { device.create_semaphore(&create_info, None) }.map_err(device_error)?;

        if let Some(debug_utils) = debug_utils {
            debug_utils.name(handle, &format!("{} timeline", label));
        }

        Ok(Self { handle })
    }

    pub(crate) fn wait(&self, device: &Device, value: u64) -> VkResult<()> {
        let semaphores = [self.handle];
        let values = [value];
        let wait_info = SemaphoreWaitInfo::default()
            .semaphores(&semaphores)
            .values(&values);

        unsafe { device.wait_semaphores(&wait_info, u64::MAX) }
    }

    pub(crate) fn signal(&self, device: &Device, value: u64) -> VkResult<()> {
        let signal_info = SemaphoreSignalInfo::default()
            .semaphore(self.handle)
            .value(value);

        unsafe { device.signal_semaphore(&signal_info) }
    }

    pub(crate) fn destroy(self, device: &Device) {
        unsafe { device.destroy_semaphore(self.handle, None) };
    }
}
