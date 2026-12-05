use ash::vk;
use gpu_allocator::AllocationError;
use rhi::ImageError;

pub(crate) fn image_error(result: vk::Result) -> ImageError {
    match result {
        vk::Result::ERROR_OUT_OF_HOST_MEMORY | vk::Result::ERROR_OUT_OF_DEVICE_MEMORY => ImageError::OutOfMemory,
        result => ImageError::Unexpected(format!("{:?}", result)),
    }
}

pub(crate) fn allocation_image_error(error: AllocationError) -> ImageError {
    match error {
        AllocationError::OutOfMemory => ImageError::OutOfMemory,
        error => ImageError::Unexpected(format!("{:?}", error)),
    }
}
