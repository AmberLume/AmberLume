use ash::vk;
use explicit_rhi::RenderSurfaceError;

pub(crate) fn render_surface_error(result: vk::Result) -> RenderSurfaceError {
    match result {
        vk::Result::ERROR_OUT_OF_HOST_MEMORY | vk::Result::ERROR_OUT_OF_DEVICE_MEMORY => RenderSurfaceError::OutOfMemory,
        vk::Result::ERROR_NATIVE_WINDOW_IN_USE_KHR => RenderSurfaceError::WindowInUse,
        vk::Result::ERROR_EXTENSION_NOT_PRESENT => RenderSurfaceError::Unsupported(format!("{:?}", result)),
        result => RenderSurfaceError::Unexpected(format!("{:?}", result)),
    }
}
