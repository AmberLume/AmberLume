use crate::device::vulkan_device::VulkanDevice;
use crate::pipeline::pipeline_error::pipeline_error;
use ash::vk::{ShaderModule, ShaderModuleCreateInfo};
use bytemuck::try_cast_slice;
use rhi::PipelineError;

pub struct ShaderModuleHandle {
    pub(crate) handle: ShaderModule,
}

impl ShaderModuleHandle {
    pub(crate) fn create(device: &VulkanDevice, code: &'static [u8]) -> Result<Self, PipelineError> {
        let code = try_cast_slice(code)
            .map_err(|error| PipelineError::Unexpected(format!("{:?}", error)))?;
        let create_info = ShaderModuleCreateInfo::default().code(code);

        let handle = unsafe { device.handle.create_shader_module(&create_info, None) }
            .map_err(pipeline_error)?;

        Ok(Self { handle })
    }

    pub(crate) fn destroy(self, device: &VulkanDevice) {
        unsafe { device.handle.destroy_shader_module(self.handle, None) };
    }
}
