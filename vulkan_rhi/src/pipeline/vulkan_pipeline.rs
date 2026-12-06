use crate::device::vulkan_device::VulkanDevice;
use crate::format::vulkan_format::vulkan_format;
use crate::pipeline::blend::vulkan_blend_factor::vulkan_blend_factor;
use crate::pipeline::blend::vulkan_blend_op::vulkan_blend_op;
use crate::pipeline::blend::vulkan_color_write_mask::vulkan_color_write_mask;
use crate::pipeline::depth::vulkan_compare_op::vulkan_compare_op;
use crate::pipeline::multisample::vulkan_sample_count::vulkan_sample_count;
use crate::pipeline::pipeline_error::pipeline_error;
use crate::pipeline::primitive::vulkan_cull_mode::vulkan_cull_mode;
use crate::pipeline::primitive::vulkan_front_face::vulkan_front_face;
use crate::pipeline::primitive::vulkan_polygon_mode::vulkan_polygon_mode;
use crate::pipeline::primitive::vulkan_primitive_topology::vulkan_primitive_topology;
use crate::pipeline::shader::vulkan_shader_stage::vulkan_shader_stage;
use crate::vulkan_rhi::VulkanRhi;
use ash::vk::{
    self, DynamicState, GraphicsPipelineCreateInfo, PipelineCache,
    PipelineColorBlendAttachmentState, PipelineColorBlendStateCreateInfo,
    PipelineDepthStencilStateCreateInfo, PipelineDynamicStateCreateInfo,
    PipelineInputAssemblyStateCreateInfo, PipelineLayout, PipelineLayoutCreateInfo,
    PipelineMultisampleStateCreateInfo, PipelineRasterizationStateCreateInfo,
    PipelineRenderingCreateInfo, PipelineShaderStageCreateInfo, PipelineVertexInputStateCreateInfo,
    PipelineViewportStateCreateInfo, PushConstantRange, ShaderModuleCreateInfo, ShaderStageFlags,
};
use bytemuck::try_cast_slice;
use rhi::{Pipeline, PipelineDescription, PipelineError};
use std::ffi::CString;
use utils::{Duplicate, Original};

pub struct VulkanPipeline {
    device: Duplicate<VulkanDevice>,

    pub(crate) layout: PipelineLayout,
    pub(crate) handle: vk::Pipeline,
}

impl Pipeline<VulkanRhi> for VulkanPipeline {
    fn create(
        device: &Original<VulkanDevice>,
        description: PipelineDescription,
    ) -> Result<Self, PipelineError> {
        let entry_points = description
            .stages
            .iter()
            .map(|stage| CString::new(stage.fn_name.as_str()))
            .collect::<Result<Vec<_>, _>>()
            .map_err(|error| PipelineError::Unexpected(format!("{:?}", error)))?;

        let push_constant_ranges = [PushConstantRange::default()
            .stage_flags(ShaderStageFlags::ALL_GRAPHICS)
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

        let mut shader_modules = Vec::with_capacity(description.stages.len());

        for stage in &description.stages {
            let created = try_cast_slice(stage.code)
                .map_err(|error| PipelineError::Unexpected(format!("{:?}", error)))
                .and_then(|code| {
                    let create_info = ShaderModuleCreateInfo::default().code(code);

                    unsafe { device.handle.create_shader_module(&create_info, None) }
                        .map_err(pipeline_error)
                });

            match created {
                Ok(shader_module) => shader_modules.push(shader_module),
                Err(error) => {
                    for shader_module in shader_modules {
                        unsafe { device.handle.destroy_shader_module(shader_module, None) };
                    }

                    unsafe { device.handle.destroy_pipeline_layout(layout, None) };

                    return Err(error);
                }
            }
        }

        let shader_stages = description
            .stages
            .iter()
            .zip(&shader_modules)
            .zip(&entry_points)
            .map(|((stage, shader_module), entry_point)| {
                PipelineShaderStageCreateInfo::default()
                    .stage(vulkan_shader_stage(stage.stage))
                    .module(*shader_module)
                    .name(entry_point)
            })
            .collect::<Vec<_>>();

        let vertex_input_info = PipelineVertexInputStateCreateInfo::default();

        let input_assembly_info = PipelineInputAssemblyStateCreateInfo::default()
            .primitive_restart_enable(false)
            .topology(vulkan_primitive_topology(description.primitive_topology));

        let viewport_info = PipelineViewportStateCreateInfo::default()
            .viewport_count(1)
            .scissor_count(1);

        let rasterization_info = PipelineRasterizationStateCreateInfo::default()
            .polygon_mode(vulkan_polygon_mode(description.polygon_mode))
            .cull_mode(vulkan_cull_mode(description.cull_mode))
            .front_face(vulkan_front_face(description.front_face))
            .depth_clamp_enable(false)
            .rasterizer_discard_enable(false)
            .depth_bias_enable(description.depth_bias_enable)
            .depth_bias_constant_factor(description.depth_bias_constant_factor)
            .depth_bias_slope_factor(description.depth_bias_slope_factor)
            .line_width(1.0);

        let multisample_info = PipelineMultisampleStateCreateInfo::default()
            .sample_shading_enable(false)
            .rasterization_samples(vulkan_sample_count(description.msaa_samples));

        let depth_stencil_info = PipelineDepthStencilStateCreateInfo::default()
            .depth_bounds_test_enable(false)
            .stencil_test_enable(false)
            .depth_test_enable(description.depth_test)
            .depth_write_enable(description.depth_write)
            .depth_compare_op(vulkan_compare_op(description.depth_compare_op));

        let color_write_mask = vulkan_color_write_mask(description.color_write_mask);

        let blend_attachment = match description.blend_enabled {
            true => {
                let mut state = PipelineColorBlendAttachmentState::default()
                    .color_write_mask(color_write_mask)
                    .blend_enable(true)
                    .alpha_blend_op(vk::BlendOp::ADD);

                if let Some(color_blend) = &description.color_blend {
                    state = state
                        .color_blend_op(vulkan_blend_op(color_blend.blend_op))
                        .src_color_blend_factor(vulkan_blend_factor(color_blend.src_blend))
                        .dst_color_blend_factor(vulkan_blend_factor(color_blend.dst_blend))
                };

                if let Some(alpha_blend) = &description.alpha_blend {
                    state = state
                        .alpha_blend_op(vulkan_blend_op(alpha_blend.blend_op))
                        .src_alpha_blend_factor(vulkan_blend_factor(alpha_blend.src_blend))
                        .dst_alpha_blend_factor(vulkan_blend_factor(alpha_blend.dst_blend))
                };

                state
            }
            false => PipelineColorBlendAttachmentState::default()
                .blend_enable(false)
                .color_write_mask(color_write_mask),
        };

        let blend_attachments = vec![blend_attachment; description.color_formats.len()];

        let color_blend_info = PipelineColorBlendStateCreateInfo::default()
            .logic_op_enable(false)
            .attachments(&blend_attachments);

        let dynamic_states = [DynamicState::VIEWPORT, DynamicState::SCISSOR];
        let dynamic_state_info =
            PipelineDynamicStateCreateInfo::default().dynamic_states(&dynamic_states);

        let color_formats = description
            .color_formats
            .iter()
            .map(|format| vulkan_format(*format))
            .collect::<Vec<_>>();
        let depth_format = description
            .depth_format
            .map(vulkan_format)
            .unwrap_or(vk::Format::UNDEFINED);

        let mut rendering_info = PipelineRenderingCreateInfo::default()
            .view_mask(description.view_mask)
            .color_attachment_formats(&color_formats)
            .depth_attachment_format(depth_format)
            .stencil_attachment_format(vk::Format::UNDEFINED);

        let pipeline_info = GraphicsPipelineCreateInfo::default()
            .push_next(&mut rendering_info)
            .stages(&shader_stages)
            .vertex_input_state(&vertex_input_info)
            .input_assembly_state(&input_assembly_info)
            .viewport_state(&viewport_info)
            .rasterization_state(&rasterization_info)
            .multisample_state(&multisample_info)
            .depth_stencil_state(&depth_stencil_info)
            .color_blend_state(&color_blend_info)
            .dynamic_state(&dynamic_state_info)
            .layout(layout);

        let created = unsafe {
            device
                .handle
                .create_graphics_pipelines(PipelineCache::null(), &[pipeline_info], None)
        };

        for shader_module in shader_modules {
            unsafe { device.handle.destroy_shader_module(shader_module, None) };
        }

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
            device: device.duplicate("pipeline"),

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
