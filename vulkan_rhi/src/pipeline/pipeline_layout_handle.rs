use crate::device::vulkan_device::VulkanDevice;
use crate::pipeline::pipeline_error::pipeline_error;
use ash::vk::{PipelineLayout, PipelineLayoutCreateInfo, PushConstantRange, ShaderStageFlags};
use rhi::PipelineError;

pub struct PipelineLayoutHandle {
    pub(crate) handle: PipelineLayout,
}

impl PipelineLayoutHandle {
    pub(crate) fn create(
        device: &VulkanDevice,
        stages: ShaderStageFlags,
        push_constants_size: u32,
        label: &str,
    ) -> Result<Self, PipelineError> {
        let push_constant_ranges = [PushConstantRange::default()
            .stage_flags(stages)
            .offset(0)
            .size(push_constants_size)];
        let create_info = match push_constants_size {
            0 => PipelineLayoutCreateInfo::default(),
            _ => PipelineLayoutCreateInfo::default().push_constant_ranges(&push_constant_ranges),
        };

        let handle = unsafe { device.handle.create_pipeline_layout(&create_info, None) }
            .map_err(pipeline_error)?;

        device.name(handle, &format!("{} layout", label));

        Ok(Self { handle })
    }

    pub(crate) fn destroy(self, device: &VulkanDevice) {
        unsafe { device.handle.destroy_pipeline_layout(self.handle, None) };
    }
}
