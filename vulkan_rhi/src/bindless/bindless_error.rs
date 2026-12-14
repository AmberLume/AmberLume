use ash::vk;
use rhi::BindlessError;

pub(crate) fn bindless_error(result: vk::Result) -> BindlessError {
    match result {
        vk::Result::ERROR_OUT_OF_HOST_MEMORY
        | vk::Result::ERROR_OUT_OF_DEVICE_MEMORY
        | vk::Result::ERROR_OUT_OF_POOL_MEMORY
        | vk::Result::ERROR_FRAGMENTED_POOL => BindlessError::OutOfMemory,
        result => BindlessError::Unexpected(format!("{:?}", result)),
    }
}
