use crate::command::vulkan_command_buffer::VulkanCommandBuffer;
use crate::compute_pipeline::vulkan_compute_pipeline::VulkanComputePipeline;
use crate::vulkan_rhi::VulkanRhi;
use ash::vk::{PipelineBindPoint, ShaderStageFlags};
use rhi::{ComputePass, PushConstants};

pub struct VulkanComputePass;

impl ComputePass<VulkanRhi> for VulkanComputePass {
    fn create() -> Self {
        Self
    }

    fn begin(&self, _command_buffer: &mut VulkanCommandBuffer) {}

    fn bind_pipeline(
        &self,
        command_buffer: &mut VulkanCommandBuffer,
        pipeline: &VulkanComputePipeline,
    ) {
        unsafe {
            command_buffer.device.handle.cmd_bind_pipeline(
                command_buffer.handle,
                PipelineBindPoint::COMPUTE,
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

    fn dispatch(&self, command_buffer: &mut VulkanCommandBuffer, x: u32, y: u32, z: u32) {
        command_buffer
            .device
            .resource_state_tracker
            .flush(command_buffer);

        unsafe {
            command_buffer
                .device
                .handle
                .cmd_dispatch(command_buffer.handle, x, y, z)
        };
    }

    fn end(self, _command_buffer: &mut VulkanCommandBuffer) {}
}
