use crate::device::vulkan_device::VulkanDevice;
use crate::pipeline::pipeline_error::pipeline_error;
use crate::pipeline::pipeline_layout_handle::PipelineLayoutHandle;
use crate::pipeline::shader::shader_module_handle::ShaderModuleHandle;
use ash::vk::{
    ComputePipelineCreateInfo, Pipeline, PipelineCache, PipelineShaderStageCreateInfo,
    ShaderStageFlags, SpecializationInfo, SpecializationMapEntry,
};
use bytemuck::cast_slice;
use rhi::{ComputePipelineDescription, PipelineError};
use std::ffi::CString;

pub struct ComputePipelineHandle {
    pub(crate) handle: Pipeline,
}

impl ComputePipelineHandle {
    pub(crate) fn create(
        device: &VulkanDevice,
        description: &ComputePipelineDescription,
        layout: &PipelineLayoutHandle,
        shader_module: &ShaderModuleHandle,
    ) -> Result<Self, PipelineError> {
        let entry_point = CString::new(description.fn_name.as_str())
            .map_err(|error| PipelineError::Unexpected(format!("{:?}", error)))?;

        let specialization_values = description
            .specialization_constants
            .iter()
            .map(|constant| constant.value)
            .collect::<Vec<u32>>();
        let specialization_entries = description
            .specialization_constants
            .iter()
            .enumerate()
            .map(|(index, constant)| {
                SpecializationMapEntry::default()
                    .constant_id(constant.id)
                    .offset((index * size_of::<u32>()) as u32)
                    .size(size_of::<u32>())
            })
            .collect::<Vec<SpecializationMapEntry>>();
        let specialization_info = SpecializationInfo::default()
            .map_entries(&specialization_entries)
            .data(cast_slice(&specialization_values));

        let mut stage = PipelineShaderStageCreateInfo::default()
            .stage(ShaderStageFlags::COMPUTE)
            .module(shader_module.handle)
            .name(&entry_point);

        if !description.specialization_constants.is_empty() {
            stage = stage.specialization_info(&specialization_info);
        }

        let pipeline_info = ComputePipelineCreateInfo::default()
            .stage(stage)
            .layout(layout.handle);

        let pipelines = unsafe {
            device
                .handle
                .create_compute_pipelines(PipelineCache::null(), &[pipeline_info], None)
        }
        .map_err(|(_, result)| pipeline_error(result))?;
        let handle = pipelines[0];

        device.name(handle, &description.label);

        Ok(Self { handle })
    }

    pub(crate) fn destroy(self, device: &VulkanDevice) {
        unsafe { device.handle.destroy_pipeline(self.handle, None) };
    }
}
