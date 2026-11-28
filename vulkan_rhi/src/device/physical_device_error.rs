use ash::vk;
use explicit_rhi::PhysicalDeviceError;

pub(crate) fn physical_device_error(result: vk::Result) -> PhysicalDeviceError {
    match result {
        vk::Result::ERROR_OUT_OF_HOST_MEMORY | vk::Result::ERROR_OUT_OF_DEVICE_MEMORY => PhysicalDeviceError::OutOfMemory,
        vk::Result::ERROR_SURFACE_LOST_KHR => PhysicalDeviceError::SurfaceLost,
        result => PhysicalDeviceError::Unexpected(format!("{:?}", result)),
    }
}
