use ash::vk;
use rhi::TimelineScopeError;

pub(crate) fn timeline_scope_error(result: vk::Result) -> TimelineScopeError {
    match result {
        vk::Result::ERROR_OUT_OF_HOST_MEMORY | vk::Result::ERROR_OUT_OF_DEVICE_MEMORY => TimelineScopeError::OutOfMemory,
        result => TimelineScopeError::Unexpected(format!("{:?}", result)),
    }
}
