use crate::buffer::vulkan_buffer::VulkanBuffer;
use crate::command::vulkan_command_buffer::VulkanCommandBuffer;
use crate::pass::vulkan_load_op::vulkan_load_op;
use crate::pass::vulkan_store_op::vulkan_store_op;
use crate::pipeline::vulkan_pipeline::VulkanPipeline;
use crate::state::vulkan_image_state::VulkanImageState;
use crate::vulkan_rhi::VulkanRhi;
use ash::vk::{self, ClearColorValue, ClearDepthStencilValue, ClearValue, DrawIndexedIndirectCommand, IndexType, PipelineBindPoint, Rect2D, RenderingAttachmentInfo, RenderingInfo, ShaderStageFlags, Viewport};
use math::{Extent2D, Offset2D};
use rhi::{ColorAttachment, DepthAttachment, LoadOp, Pass, PushConstants};
use std::mem::size_of;

pub struct VulkanPass;

impl Pass<VulkanRhi> for VulkanPass {
    fn create() -> Self {
        Self
    }

    fn begin(
        &self,
        command_buffer: &mut VulkanCommandBuffer,
        colors: &[ColorAttachment<VulkanRhi>],
        depth: Option<DepthAttachment<VulkanRhi>>,
    ) {
        let tracker = &command_buffer.device.resource_state_tracker;

        for color in colors {
            tracker.transition_layer(command_buffer, color.layer, VulkanImageState::COLOR_ATTACHMENT);
        }

        if let Some(depth) = &depth {
            tracker.transition_layer(command_buffer, depth.layer, VulkanImageState::DEPTH_ATTACHMENT);
        }

        tracker.flush(command_buffer);

        let color_attachments = colors
            .iter()
            .map(|color| {
                let clear_value = match color.load {
                    LoadOp::Clear(clear) => ClearValue {
                        color: ClearColorValue {
                            float32: [clear.red, clear.green, clear.blue, clear.alpha],
                        },
                    },
                    LoadOp::Load | LoadOp::DontCare => ClearValue::default(),
                };

                RenderingAttachmentInfo::default()
                    .image_view(color.layer.mips[0].view)
                    .image_layout(VulkanImageState::COLOR_ATTACHMENT.layout)
                    .load_op(vulkan_load_op(&color.load))
                    .store_op(vulkan_store_op(color.store))
                    .clear_value(clear_value)
            })
            .collect::<Vec<_>>();

        let depth_attachment = depth.as_ref().map(|depth| {
            let clear_value = match depth.load {
                LoadOp::Clear(clear) => ClearValue {
                    depth_stencil: ClearDepthStencilValue {
                        depth: clear,
                        stencil: 0,
                    },
                },
                LoadOp::Load | LoadOp::DontCare => ClearValue::default(),
            };

            RenderingAttachmentInfo::default()
                .image_view(depth.layer.mips[0].view)
                .image_layout(VulkanImageState::DEPTH_ATTACHMENT.layout)
                .load_op(vulkan_load_op(&depth.load))
                .store_op(vulkan_store_op(depth.store))
                .clear_value(clear_value)
        });

        let size = colors
            .first()
            .map(|color| color.layer.extent)
            .or(depth.as_ref().map(|depth| depth.layer.extent))
            .expect("A pass draws into at least one image");
        let render_area = Rect2D {
            offset: vk::Offset2D { x: 0, y: 0 },
            extent: vk::Extent2D {
                width: size.width,
                height: size.height,
            },
        };

        let mut rendering_info = RenderingInfo::default()
            .render_area(render_area)
            .layer_count(1)
            .color_attachments(&color_attachments);

        if let Some(depth_attachment) = &depth_attachment {
            rendering_info = rendering_info.depth_attachment(depth_attachment);
        }

        unsafe {
            command_buffer
                .device
                .handle
                .cmd_begin_rendering(command_buffer.handle, &rendering_info)
        };
    }

    fn set_viewport(
        &self,
        command_buffer: &mut VulkanCommandBuffer,
        offset: Offset2D,
        extent: Extent2D,
        min_depth: f32,
        max_depth: f32,
    ) {
        let viewport = Viewport {
            x: offset.x as f32,
            y: offset.y as f32,
            width: extent.width as f32,
            height: extent.height as f32,
            min_depth,
            max_depth,
        };

        unsafe {
            command_buffer
                .device
                .handle
                .cmd_set_viewport(command_buffer.handle, 0, &[viewport])
        };
    }

    fn set_scissor(&self, command_buffer: &mut VulkanCommandBuffer, offset: Offset2D, extent: Extent2D) {
        let scissor = Rect2D {
            offset: vk::Offset2D {
                x: offset.x,
                y: offset.y,
            },
            extent: vk::Extent2D {
                width: extent.width,
                height: extent.height,
            },
        };

        unsafe {
            command_buffer
                .device
                .handle
                .cmd_set_scissor(command_buffer.handle, 0, &[scissor])
        };
    }

    fn bind_pipeline(&self, command_buffer: &mut VulkanCommandBuffer, pipeline: &VulkanPipeline) {
        unsafe {
            command_buffer.device.handle.cmd_bind_pipeline(
                command_buffer.handle,
                PipelineBindPoint::GRAPHICS,
                pipeline.handle.handle,
            )
        };
    }

    fn push_constants<P: PushConstants<VulkanRhi>>(
        &self,
        command_buffer: &mut VulkanCommandBuffer,
        push_constants: &P,
    ) {
        push_constants.access(command_buffer);

        unsafe {
            command_buffer.device.handle.cmd_push_constants(
                command_buffer.handle,
                command_buffer.device.pipeline_layout.handle,
                ShaderStageFlags::ALL,
                0,
                push_constants.data().as_ref(),
            )
        };
    }

    fn bind_index_buffer(&self, command_buffer: &mut VulkanCommandBuffer, buffer: &VulkanBuffer, offset: u64) {
        unsafe {
            command_buffer.device.handle.cmd_bind_index_buffer(
                command_buffer.handle,
                buffer.handle,
                offset,
                IndexType::UINT32,
            )
        };
    }

    fn draw(
        &self,
        command_buffer: &mut VulkanCommandBuffer,
        vertex_count: u32,
        instance_count: u32,
        first_vertex: u32,
        first_instance: u32,
    ) {
        unsafe {
            command_buffer.device.handle.cmd_draw(
                command_buffer.handle,
                vertex_count,
                instance_count,
                first_vertex,
                first_instance,
            )
        };
    }

    fn draw_indexed(
        &self,
        command_buffer: &mut VulkanCommandBuffer,
        index_count: u32,
        instance_count: u32,
        first_index: u32,
        vertex_offset: i32,
        first_instance: u32,
    ) {
        unsafe {
            command_buffer.device.handle.cmd_draw_indexed(
                command_buffer.handle,
                index_count,
                instance_count,
                first_index,
                vertex_offset,
                first_instance,
            )
        };
    }

    fn draw_indexed_indirect_count(
        &self,
        command_buffer: &mut VulkanCommandBuffer,
        commands: &VulkanBuffer,
        commands_offset: u64,
        count: &VulkanBuffer,
        count_offset: u64,
        max_draw_count: u32,
    ) {
        let device = &command_buffer.device;
        let stride = size_of::<DrawIndexedIndirectCommand>() as u32;

        match device.physical_device.draw_indirect_count {
            true => unsafe {
                device.handle.cmd_draw_indexed_indirect_count(
                    command_buffer.handle,
                    commands.handle,
                    commands_offset,
                    count.handle,
                    count_offset,
                    max_draw_count,
                    stride,
                )
            },
            false => unsafe {
                device.handle.cmd_draw_indexed_indirect(
                    command_buffer.handle,
                    commands.handle,
                    commands_offset,
                    max_draw_count,
                    stride,
                )
            },
        }
    }

    fn end(self, command_buffer: &mut VulkanCommandBuffer) {
        unsafe { command_buffer.device.handle.cmd_end_rendering(command_buffer.handle) };
    }
}
