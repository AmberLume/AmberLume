use ash::vk;
use rhi::{BufferError, CommandBufferError, DeviceError, DirectStorageError};

pub(crate) fn direct_storage_error(result: vk::Result) -> DirectStorageError {
    match result {
        vk::Result::ERROR_OUT_OF_HOST_MEMORY | vk::Result::ERROR_OUT_OF_DEVICE_MEMORY => {
            DirectStorageError::OutOfMemory
        }
        vk::Result::ERROR_DEVICE_LOST => DirectStorageError::DeviceLost,
        result => DirectStorageError::Unexpected(format!("{:?}", result)),
    }
}

pub(crate) fn device_direct_storage_error(error: DeviceError) -> DirectStorageError {
    match error {
        DeviceError::DeviceLost => DirectStorageError::DeviceLost,
        DeviceError::OutOfMemory => DirectStorageError::OutOfMemory,
        DeviceError::Unsupported(what) | DeviceError::Unexpected(what) => {
            DirectStorageError::Unexpected(what)
        }
    }
}

pub(crate) fn buffer_direct_storage_error(error: BufferError) -> DirectStorageError {
    match error {
        BufferError::OutOfMemory => DirectStorageError::OutOfMemory,
        BufferError::Unexpected(what) => DirectStorageError::Unexpected(what),
    }
}

pub(crate) fn command_buffer_direct_storage_error(error: CommandBufferError) -> DirectStorageError {
    match error {
        CommandBufferError::OutOfMemory => DirectStorageError::OutOfMemory,
        CommandBufferError::Unexpected(what) => DirectStorageError::Unexpected(what),
    }
}
