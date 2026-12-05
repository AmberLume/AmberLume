use ash::vk;
use gpu_allocator::AllocationError;
use rhi::BufferError;

pub(crate) fn buffer_error(result: vk::Result) -> BufferError {
    match result {
        vk::Result::ERROR_OUT_OF_HOST_MEMORY | vk::Result::ERROR_OUT_OF_DEVICE_MEMORY => {
            BufferError::OutOfMemory
        }
        result => BufferError::Unexpected(format!("{:?}", result)),
    }
}

pub(crate) fn allocation_buffer_error(error: AllocationError) -> BufferError {
    match error {
        AllocationError::OutOfMemory => BufferError::OutOfMemory,
        error => BufferError::Unexpected(format!("{:?}", error)),
    }
}
