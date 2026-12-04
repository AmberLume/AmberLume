use crate::command::vulkan_command_buffer::VulkanCommandBuffer;
use crate::device::debug_utils::DebugUtils;
use crate::device::vulkan_device::VulkanDevice;
use crate::semaphore::timeline_semaphore::TimelineSemaphore;
use ash::Device;
use ash::prelude::VkResult;
use ash::vk::{
    CommandBufferSubmitInfo, Fence, PipelineStageFlags2, PresentInfoKHR, Queue,
    SemaphoreSubmitInfo, SubmitInfo2,
};
use parking_lot::Mutex;
use rhi::DeviceError;
use std::slice::from_ref;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

pub(crate) struct VulkanQueue {
    pub family: u32,
    queue: Arc<Mutex<Queue>>,

    semaphore: TimelineSemaphore,
    submitted: AtomicU64,
}

impl VulkanQueue {
    pub fn create(
        device: &Device,
        debug_utils: Option<&DebugUtils>,
        family: u32,
        label: &str,
    ) -> Result<Self, DeviceError> {
        let queue = unsafe { device.get_device_queue(family, 0) };

        let semaphore = TimelineSemaphore::create(device, debug_utils, label)?;

        if let Some(debug_utils) = debug_utils {
            debug_utils.name(queue, label);
        }

        Ok(Self {
            family,
            queue: Arc::new(Mutex::new(queue)),

            semaphore,
            submitted: AtomicU64::new(0),
        })
    }

    pub fn share(
        &self,
        device: &Device,
        debug_utils: Option<&DebugUtils>,
        label: &str,
    ) -> Result<Self, DeviceError> {
        let semaphore = TimelineSemaphore::create(device, debug_utils, label)?;

        Ok(Self {
            family: self.family,
            queue: self.queue.clone(),

            semaphore,
            submitted: AtomicU64::new(0),
        })
    }

    pub fn submit(
        &self,
        device: &VulkanDevice,
        command_buffer: &VulkanCommandBuffer,
        waits: &[SemaphoreSubmitInfo],
        signal: Option<SemaphoreSubmitInfo>,
    ) -> VkResult<u64> {
        let queue = self.queue.lock();

        let value = self.submitted.load(Ordering::Relaxed) + 1;
        let timeline = SemaphoreSubmitInfo::default()
            .semaphore(self.semaphore.handle)
            .value(value)
            .stage_mask(PipelineStageFlags2::ALL_COMMANDS);

        let both;
        let signals = match signal {
            Some(signal) => {
                both = [signal, timeline];

                both.as_slice()
            }
            None => from_ref(&timeline),
        };
        let command_buffers =
            [CommandBufferSubmitInfo::default().command_buffer(command_buffer.handle)];

        let submit = SubmitInfo2::default()
            .wait_semaphore_infos(waits)
            .command_buffer_infos(&command_buffers)
            .signal_semaphore_infos(signals);

        unsafe {
            device
                .handle
                .queue_submit2(*queue, &[submit], Fence::null())
        }?;

        self.submitted.store(value, Ordering::Relaxed);

        Ok(value)
    }

    pub fn present(&self, device: &VulkanDevice, present_info: &PresentInfoKHR) -> VkResult<bool> {
        let queue = self.queue.lock();

        unsafe { device.swapchain_loader.queue_present(*queue, present_info) }
    }

    pub fn wait(&self, device: &VulkanDevice, value: u64) -> VkResult<()> {
        self.semaphore.wait(&device.handle, value)
    }

    pub fn wait_idle(&self, device: &VulkanDevice) -> VkResult<()> {
        let queue = self.queue.lock();

        unsafe { device.handle.queue_wait_idle(*queue) }
    }

    pub fn destroy(self, device: &Device) {
        self.semaphore.destroy(device)
    }
}
