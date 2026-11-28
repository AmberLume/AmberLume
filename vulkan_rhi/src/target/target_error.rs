use ash::vk;
use explicit_rhi::TargetError;

pub(crate) fn target_error(result: vk::Result) -> TargetError {
    match result {
        vk::Result::ERROR_OUT_OF_HOST_MEMORY | vk::Result::ERROR_OUT_OF_DEVICE_MEMORY => TargetError::OutOfMemory,
        vk::Result::ERROR_SURFACE_LOST_KHR => TargetError::SurfaceLost,
        vk::Result::ERROR_DEVICE_LOST => TargetError::DeviceLost,
        result => TargetError::Unexpected(format!("{:?}", result)),
    }
}
