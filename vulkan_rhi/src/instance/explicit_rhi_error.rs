use ash::vk;
use explicit_rhi::ExplicitRhiError;

pub(crate) fn explicit_rhi_error(result: vk::Result) -> ExplicitRhiError {
    match result {
        vk::Result::ERROR_OUT_OF_HOST_MEMORY | vk::Result::ERROR_OUT_OF_DEVICE_MEMORY => ExplicitRhiError::OutOfMemory,
        vk::Result::ERROR_INITIALIZATION_FAILED | vk::Result::ERROR_INCOMPATIBLE_DRIVER => ExplicitRhiError::Unavailable,
        vk::Result::ERROR_LAYER_NOT_PRESENT | vk::Result::ERROR_EXTENSION_NOT_PRESENT => {
            ExplicitRhiError::Unsupported(format!("{:?}", result))
        }
        result => ExplicitRhiError::Unexpected(format!("{:?}", result)),
    }
}
