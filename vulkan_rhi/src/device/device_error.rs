use ash::vk;
use explicit_rhi::DeviceError;

pub(crate) fn device_error(result: vk::Result) -> DeviceError {
    match result {
        vk::Result::ERROR_OUT_OF_HOST_MEMORY | vk::Result::ERROR_OUT_OF_DEVICE_MEMORY => DeviceError::OutOfMemory,
        vk::Result::ERROR_DEVICE_LOST => DeviceError::DeviceLost,
        vk::Result::ERROR_EXTENSION_NOT_PRESENT | vk::Result::ERROR_FEATURE_NOT_PRESENT => {
            DeviceError::Unsupported(format!("{:?}", result))
        }
        result => DeviceError::Unexpected(format!("{:?}", result)),
    }
}
