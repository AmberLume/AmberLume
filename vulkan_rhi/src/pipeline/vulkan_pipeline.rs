use crate::device::vulkan_device::VulkanDevice;
use crate::pipeline::pipeline_handle::PipelineHandle;
use crate::pipeline::pipeline_layout_handle::PipelineLayoutHandle;
use crate::pipeline::shader::shader_module_handle::ShaderModuleHandle;
use crate::vulkan_rhi::VulkanRhi;
use ash::vk::ShaderStageFlags;
use rhi::{Pipeline, PipelineDescription, PipelineError};
use rollback::rollback;
use utils::{Duplicate, Original};

pub struct VulkanPipeline {
    device: Duplicate<VulkanDevice>,

    pub(crate) layout: PipelineLayoutHandle,
    pub(crate) handle: PipelineHandle,
}

impl Pipeline<VulkanRhi> for VulkanPipeline {
    #[rollback]
    fn create(
        device: &Original<VulkanDevice>,
        description: PipelineDescription,
    ) -> Result<Self, PipelineError> {
        let layout = rollback!(
            PipelineLayoutHandle::create(
                device,
                ShaderStageFlags::ALL_GRAPHICS,
                description.push_constants_size,
                &description.label,
            )?,
            layout.destroy(device)
        );

        let shader_modules: Vec<ShaderModuleHandle> = description.stages.iter().map(|stage| {
            rollback!(
                ShaderModuleHandle::create(device, stage.code)?,
                |shader_module| shader_module.destroy(device),
            )
        }).collect();

        let handle = rollback!(
            PipelineHandle::create(device, &description, &layout, &shader_modules)?,
            handle.destroy(device)
        );

        for shader_module in shader_modules {
            shader_module.destroy(device);
        }

        Ok(Self {
            device: device.duplicate("pipeline"),

            layout,
            handle,
        })
    }

    fn destroy(self) {
        self.handle.destroy(&self.device);
        self.layout.destroy(&self.device);
    }
}
