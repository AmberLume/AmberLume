use ash::vk;
use explicit_rhi::CommandBufferError;

pub(crate) fn command_buffer_error(result: vk::Result) -> CommandBufferError {
    match result {
        vk::Result::ERROR_OUT_OF_HOST_MEMORY | vk::Result::ERROR_OUT_OF_DEVICE_MEMORY => CommandBufferError::OutOfMemory,
        result => CommandBufferError::Unexpected(format!("{:?}", result)),
    }
}
