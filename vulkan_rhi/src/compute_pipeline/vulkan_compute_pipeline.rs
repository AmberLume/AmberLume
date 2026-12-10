use crate::compute_pipeline::compute_pipeline_handle::ComputePipelineHandle;
use crate::device::vulkan_device::VulkanDevice;
use crate::pipeline::pipeline_layout_handle::PipelineLayoutHandle;
use crate::pipeline::shader::shader_module_handle::ShaderModuleHandle;
use crate::vulkan_rhi::VulkanRhi;
use ash::vk::ShaderStageFlags;
use rhi::{ComputePipeline, ComputePipelineDescription, PipelineError};
use rollback::rollback;
use utils::{Duplicate, Original};

pub struct VulkanComputePipeline {
    device: Duplicate<VulkanDevice>,

    pub(crate) layout: PipelineLayoutHandle,
    pub(crate) handle: ComputePipelineHandle,
}

impl ComputePipeline<VulkanRhi> for VulkanComputePipeline {
    #[rollback]
    fn create(
        device: &Original<VulkanDevice>,
        description: ComputePipelineDescription,
    ) -> Result<Self, PipelineError> {
        let layout = rollback!(
            PipelineLayoutHandle::create(
                device,
                ShaderStageFlags::COMPUTE,
                description.push_constants_size,
                &description.label,
            )?,
            layout.destroy(device)
        );

        let shader_module = rollback!(
            ShaderModuleHandle::create(device, description.code)?,
            shader_module.destroy(device)
        );

        let handle = rollback!(
            ComputePipelineHandle::create(device, &description, &layout, &shader_module)?,
            handle.destroy(device)
        );

        shader_module.destroy(device);

        Ok(Self {
            device: device.duplicate("compute pipeline"),

            layout,
            handle,
        })
    }

    fn destroy(self) {
        self.handle.destroy(&self.device);
        self.layout.destroy(&self.device);
    }
}
