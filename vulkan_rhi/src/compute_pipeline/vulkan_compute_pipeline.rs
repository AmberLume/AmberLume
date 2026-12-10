use crate::device::vulkan_device::VulkanDevice;
use crate::pipeline::pipeline_error::pipeline_error;
use crate::vulkan_rhi::VulkanRhi;
use ash::vk::{
    self, ComputePipelineCreateInfo, PipelineCache, PipelineLayout, PipelineLayoutCreateInfo,
    PipelineShaderStageCreateInfo, PushConstantRange, ShaderModuleCreateInfo, ShaderStageFlags,
    SpecializationInfo, SpecializationMapEntry,
};
use bytemuck::{cast_slice, try_cast_slice};
use rhi::{ComputePipeline, ComputePipelineDescription, PipelineError};
use std::ffi::CString;
use utils::{Duplicate, Original};

pub struct VulkanComputePipeline {
    device: Duplicate<VulkanDevice>,

    pub(crate) layout: PipelineLayout,
    pub(crate) handle: vk::Pipeline,
}

impl ComputePipeline<VulkanRhi> for VulkanComputePipeline {
    fn create(
        device: &Original<VulkanDevice>,
        description: ComputePipelineDescription,
    ) -> Result<Self, PipelineError> {
        let entry_point = CString::new(description.fn_name.as_str())
            .map_err(|error| PipelineError::Unexpected(format!("{:?}", error)))?;
        let code = try_cast_slice(description.code)
            .map_err(|error| PipelineError::Unexpected(format!("{:?}", error)))?;

        let push_constant_ranges = [PushConstantRange::default()
            .stage_flags(ShaderStageFlags::COMPUTE)
            .offset(0)
            .size(description.push_constants_size)];
        let layout_create_info = match description.push_constants_size {
            0 => PipelineLayoutCreateInfo::default(),
            _ => PipelineLayoutCreateInfo::default().push_constant_ranges(&push_constant_ranges),
        };

        let layout = unsafe {
            device
                .handle
                .create_pipeline_layout(&layout_create_info, None)
        }
        .map_err(pipeline_error)?;

        let shader_module_create_info = ShaderModuleCreateInfo::default().code(code);

        let shader_module = match unsafe {
            device
                .handle
                .create_shader_module(&shader_module_create_info, None)
        } {
            Ok(shader_module) => shader_module,
            Err(result) => {
                unsafe { device.handle.destroy_pipeline_layout(layout, None) };

                return Err(pipeline_error(result));
            }
        };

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
            .module(shader_module)
            .name(&entry_point);

        if !description.specialization_constants.is_empty() {
            stage = stage.specialization_info(&specialization_info);
        }

        let pipeline_info = ComputePipelineCreateInfo::default()
            .stage(stage)
            .layout(layout);

        let created = unsafe {
            device
                .handle
                .create_compute_pipelines(PipelineCache::null(), &[pipeline_info], None)
        };

        unsafe { device.handle.destroy_shader_module(shader_module, None) };

        let handle = match created {
            Ok(pipelines) => pipelines[0],
            Err((_, result)) => {
                unsafe { device.handle.destroy_pipeline_layout(layout, None) };

                return Err(pipeline_error(result));
            }
        };

        device.name(layout, &format!("{} layout", description.label));
        device.name(handle, &description.label);

        Ok(Self {
            device: device.duplicate("compute pipeline"),

            layout,
            handle,
        })
    }

    fn destroy(self) {
        unsafe {
            self.device.handle.destroy_pipeline(self.handle, None);
            self.device
                .handle
                .destroy_pipeline_layout(self.layout, None);
        }
    }
}
