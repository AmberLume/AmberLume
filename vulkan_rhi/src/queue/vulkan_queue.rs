use crate::command::vulkan_command_buffer::VulkanCommandBuffer;
use crate::device::debug_utils::DebugUtils;
use crate::device::device_error::device_error;
use crate::device::vulkan_device::VulkanDevice;
use ash::prelude::VkResult;
use ash::vk::{
    CommandBufferSubmitInfo, Fence, PipelineStageFlags2, PresentInfoKHR, Queue,
    Semaphore, SemaphoreCreateInfo, SemaphoreSubmitInfo, SemaphoreType, SemaphoreTypeCreateInfo,
    SemaphoreWaitInfo, SubmitInfo2,
};
use ash::Device;
use explicit_rhi::DeviceError;
use parking_lot::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};

pub(crate) struct VulkanQueue {
    pub family: u32,
    queue: Mutex<Queue>,

    timeline: Semaphore,
    submitted: AtomicU64,
}

impl VulkanQueue {
    pub fn create(
        device: &Device,
        debug_utils: Option<&DebugUtils>,
        family: u32,
        name: &str,
    ) -> Result<Self, DeviceError> {
        let queue = unsafe { device.get_device_queue(family, 0) };

        let mut type_create_info = SemaphoreTypeCreateInfo::default()
            .semaphore_type(SemaphoreType::TIMELINE)
            .initial_value(0);
        let create_info = SemaphoreCreateInfo::default()
            .push_next(&mut type_create_info);

        let timeline = unsafe { device.create_semaphore(&create_info, None) }.map_err(device_error)?;

        if let Some(debug_utils) = debug_utils {
            debug_utils.name(queue, name);
            debug_utils.name(timeline, &format!("{} timeline", name));
        }

        Ok(Self {
            family,
            queue: Mutex::new(queue),

            timeline,
            submitted: AtomicU64::new(0),
        })
    }

    pub fn submit(
        &self,
        device: &VulkanDevice,
        command_buffer: &VulkanCommandBuffer,
        waits: &[SemaphoreSubmitInfo],
        signals: &[SemaphoreSubmitInfo],
    ) -> VkResult<u64> {
        let queue = self.queue.lock();

        let value = self.submitted.load(Ordering::Relaxed) + 1;
        let timeline = SemaphoreSubmitInfo::default()
            .semaphore(self.timeline)
            .value(value)
            .stage_mask(PipelineStageFlags2::ALL_COMMANDS);

        let signals = signals
            .iter()
            .copied()
            .chain([timeline])
            .collect::<Vec<SemaphoreSubmitInfo>>();
        let command_buffers = [
            CommandBufferSubmitInfo::default()
                .command_buffer(command_buffer.handle)
        ];

        let submit = SubmitInfo2::default()
            .wait_semaphore_infos(waits)
            .command_buffer_infos(&command_buffers)
            .signal_semaphore_infos(&signals);

        unsafe { device.handle.queue_submit2(*queue, &[submit], Fence::null()) }?;

        self.submitted.store(value, Ordering::Relaxed);

        Ok(value)
    }

    pub fn present(
        &self,
        device: &VulkanDevice,
        present_info: &PresentInfoKHR,
    ) -> VkResult<bool> {
        let queue = self.queue.lock();

        unsafe { device.swapchain_loader.queue_present(*queue, present_info) }
    }

    pub fn wait(&self, device: &VulkanDevice, value: u64) -> VkResult<()> {
        let semaphores = [self.timeline];
        let values = [value];
        let wait_info = SemaphoreWaitInfo::default()
            .semaphores(&semaphores)
            .values(&values);

        unsafe { device.handle.wait_semaphores(&wait_info, u64::MAX) }
    }

    pub fn wait_idle(&self, device: &VulkanDevice) -> VkResult<()> {
        let queue = self.queue.lock();

        unsafe { device.handle.queue_wait_idle(*queue) }
    }

    pub fn destroy(self, device: &Device) {
        unsafe { device.destroy_semaphore(self.timeline, None) };
    }
}
