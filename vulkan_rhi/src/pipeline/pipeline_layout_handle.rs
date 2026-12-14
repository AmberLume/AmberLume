use crate::bindless::bindless_layout_handle::BindlessLayoutHandle;
use ash::prelude::VkResult;
use ash::vk::{PipelineLayout, PipelineLayoutCreateInfo, PushConstantRange, ShaderStageFlags};

pub struct PipelineLayoutHandle {
    pub(crate) handle: PipelineLayout,
}

impl PipelineLayoutHandle {
    pub(crate) fn create(
        device: &ash::Device,
        bindless_layout: &BindlessLayoutHandle,
    ) -> VkResult<Self> {
        let set_layouts = [bindless_layout.handle];
        let push_constant_ranges = [PushConstantRange::default()
            .stage_flags(ShaderStageFlags::ALL)
            .offset(0)
            .size(128)];
        let create_info = PipelineLayoutCreateInfo::default()
            .set_layouts(&set_layouts)
            .push_constant_ranges(&push_constant_ranges);

        let handle = unsafe { device.create_pipeline_layout(&create_info, None) }?;

        Ok(Self { handle })
    }

    pub(crate) fn destroy(self, device: &ash::Device) {
        unsafe { device.destroy_pipeline_layout(self.handle, None) };
    }
}
