use crate::command::vulkan_command_buffer::VulkanCommandBuffer;
use crate::device::vulkan_device::VulkanDevice;
use crate::frame::frame_error::{command_buffer_frame_error, frame_error};
use crate::state::vulkan_image_state::VulkanImageState;
use crate::target::vulkan_target_image::VulkanTargetImage;
use crate::vulkan_rhi::VulkanRhi;
use ash::vk::{PipelineStageFlags2, SemaphoreSubmitInfo};
use rhi::{CommandBuffer, Frame, FrameError, TargetImage};
use utils::{Duplicate, Original};

pub struct VulkanFrame {
    device: Duplicate<VulkanDevice>,

    command_buffer: VulkanCommandBuffer,

    submitted: u64,
}

impl Frame<VulkanRhi> for VulkanFrame {
    fn create(device: &Original<VulkanDevice>) -> Result<Self, FrameError> {
        let command_buffer = VulkanCommandBuffer::create(device, &device.queues.graphics)
            .map_err(command_buffer_frame_error)?;

        Ok(Self {
            device: device.duplicate("frame"),

            command_buffer,

            submitted: 0,
        })
    }

    fn reset(&mut self) -> Result<(), FrameError> {
        self.device
            .queues
            .graphics
            .wait(&self.device, self.submitted)
            .map_err(frame_error)?;

        self.command_buffer.reset().map_err(command_buffer_frame_error)
    }

    fn command_buffer(&mut self) -> &mut VulkanCommandBuffer {
        &mut self.command_buffer
    }

    fn submit(&mut self, image: &VulkanTargetImage) -> Result<(), FrameError> {
        let tracker = &self.device.resource_state_tracker;

        tracker.transition_image(
            &self.command_buffer,
            image.image(),
            0..image.image().subresource_range.level_count,
            VulkanImageState::PRESENT,
        );
        tracker.flush(&self.command_buffer);

        self.command_buffer.end().map_err(command_buffer_frame_error)?;

        let waits = [SemaphoreSubmitInfo::default()
            .semaphore(image.acquire_semaphore)
            .stage_mask(PipelineStageFlags2::COLOR_ATTACHMENT_OUTPUT)];
        let signal = SemaphoreSubmitInfo::default()
            .semaphore(image.swapchain_image.present_semaphore)
            .stage_mask(PipelineStageFlags2::ALL_COMMANDS);

        let submitted = self
            .device
            .queues
            .graphics
            .submit(&self.device, &self.command_buffer, &waits, Some(signal))
            .map_err(frame_error)?;

        self.submitted = submitted;

        Ok(())
    }

    fn destroy(self) -> Result<(), FrameError> {
        let idle = self
            .device
            .queues
            .graphics
            .wait(&self.device, self.submitted)
            .map_err(frame_error);

        self.command_buffer.destroy();

        idle
    }
}
