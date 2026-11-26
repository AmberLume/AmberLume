use ash::vk;
use explicit_rhi::SurfaceError;

pub(crate) fn surface_error(result: vk::Result) -> SurfaceError {
    match result {
        vk::Result::ERROR_OUT_OF_HOST_MEMORY | vk::Result::ERROR_OUT_OF_DEVICE_MEMORY => SurfaceError::OutOfMemory,
        vk::Result::ERROR_NATIVE_WINDOW_IN_USE_KHR => SurfaceError::WindowInUse,
        vk::Result::ERROR_EXTENSION_NOT_PRESENT => SurfaceError::Unsupported(format!("{:?}", result)),
        result => SurfaceError::Unexpected(format!("{:?}", result)),
    }
}
