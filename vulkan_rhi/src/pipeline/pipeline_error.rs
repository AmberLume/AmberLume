use ash::vk;
use rhi::PipelineError;

pub(crate) fn pipeline_error(result: vk::Result) -> PipelineError {
    match result {
        vk::Result::ERROR_OUT_OF_HOST_MEMORY | vk::Result::ERROR_OUT_OF_DEVICE_MEMORY => PipelineError::OutOfMemory,
        result => PipelineError::Unexpected(format!("{:?}", result)),
    }
}
