use ash::vk;
use rhi::SamplerError;

pub(crate) fn sampler_error(result: vk::Result) -> SamplerError {
    match result {
        vk::Result::ERROR_OUT_OF_HOST_MEMORY | vk::Result::ERROR_OUT_OF_DEVICE_MEMORY => SamplerError::OutOfMemory,
        result => SamplerError::Unexpected(format!("{:?}", result)),
    }
}
