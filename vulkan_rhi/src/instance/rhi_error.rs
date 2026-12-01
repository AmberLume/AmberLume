use ash::vk;
use rhi::RhiError;

pub(crate) fn rhi_error(result: vk::Result) -> RhiError {
    match result {
        vk::Result::ERROR_OUT_OF_HOST_MEMORY | vk::Result::ERROR_OUT_OF_DEVICE_MEMORY => RhiError::OutOfMemory,
        vk::Result::ERROR_INITIALIZATION_FAILED | vk::Result::ERROR_INCOMPATIBLE_DRIVER => RhiError::Unavailable,
        vk::Result::ERROR_LAYER_NOT_PRESENT | vk::Result::ERROR_EXTENSION_NOT_PRESENT => {
            RhiError::Unsupported(format!("{:?}", result))
        }
        result => RhiError::Unexpected(format!("{:?}", result)),
    }
}
