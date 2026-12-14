use crate::compute_pipeline::compute_pipeline_handle::ComputePipelineHandle;
use crate::device::vulkan_device::VulkanDevice;
use crate::pipeline::shader::shader_module_handle::ShaderModuleHandle;
use crate::vulkan_rhi::VulkanRhi;
use rhi::{ComputePipeline, ComputePipelineDescription, PipelineError};
use rollback::rollback;
use utils::{Duplicate, Original};

pub struct VulkanComputePipeline {
    device: Duplicate<VulkanDevice>,

    pub(crate) handle: ComputePipelineHandle,
}

impl ComputePipeline<VulkanRhi> for VulkanComputePipeline {
    #[rollback]
    fn create(
        device: &Original<VulkanDevice>,
        description: ComputePipelineDescription,
    ) -> Result<Self, PipelineError> {
        let shader_module = rollback!(
            ShaderModuleHandle::create(device, description.code)?,
            shader_module.destroy(device)
        );

        let handle = rollback!(
            ComputePipelineHandle::create(device, &description, &device.pipeline_layout, &shader_module)?,
            handle.destroy(device)
        );

        shader_module.destroy(device);

        Ok(Self {
            device: device.duplicate("compute pipeline"),

            handle,
        })
    }

    fn destroy(self) {
        self.handle.destroy(&self.device);
    }
}
