use ash::vk;
use explicit_rhi::{CommandBufferError, FrameError};

pub(crate) fn frame_error(result: vk::Result) -> FrameError {
    match result {
        vk::Result::ERROR_OUT_OF_HOST_MEMORY | vk::Result::ERROR_OUT_OF_DEVICE_MEMORY => FrameError::OutOfMemory,
        vk::Result::ERROR_DEVICE_LOST => FrameError::DeviceLost,
        result => FrameError::Unexpected(format!("{:?}", result)),
    }
}

pub(crate) fn command_buffer_frame_error(error: CommandBufferError) -> FrameError {
    match error {
        CommandBufferError::OutOfMemory => FrameError::OutOfMemory,
        CommandBufferError::Unexpected(what) => FrameError::Unexpected(what),
    }
}
