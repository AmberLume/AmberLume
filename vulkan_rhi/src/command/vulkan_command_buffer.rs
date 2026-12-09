use crate::command::command_buffer_error::command_buffer_error;
use crate::device::vulkan_device::VulkanDevice;
use crate::queue::vulkan_queue::VulkanQueue;
use crate::vulkan_rhi::VulkanRhi;
use ash::vk::{
    self, CommandBufferAllocateInfo, CommandBufferBeginInfo, CommandBufferLevel,
    BufferMemoryBarrier2, CommandBufferUsageFlags, CommandPool, CommandPoolCreateFlags,
    CommandPoolCreateInfo, CommandPoolResetFlags, ImageMemoryBarrier2,
};
use parking_lot::Mutex;
use rhi::{CommandBuffer, CommandBufferError};
use utils::{Duplicate, Original};

pub struct VulkanCommandBuffer {
    pub(crate) device: Duplicate<VulkanDevice>,

    pool: CommandPool,
    pub(crate) handle: vk::CommandBuffer,

    pub(crate) pending_images: Mutex<Vec<ImageMemoryBarrier2<'static>>>,
    pub(crate) pending_buffers: Mutex<Vec<BufferMemoryBarrier2<'static>>>,
}

impl VulkanCommandBuffer {
    pub(crate) fn create(
        device: &Original<VulkanDevice>,
        queue: &VulkanQueue,
    ) -> Result<Self, CommandBufferError> {
        let pool_create_info = CommandPoolCreateInfo::default()
            .queue_family_index(queue.family)
            .flags(CommandPoolCreateFlags::TRANSIENT);

        let pool = unsafe { device.handle.create_command_pool(&pool_create_info, None) }
            .map_err(command_buffer_error)?;

        let allocate_info = CommandBufferAllocateInfo::default()
            .command_pool(pool)
            .level(CommandBufferLevel::PRIMARY)
            .command_buffer_count(1);

        let handle = match unsafe { device.handle.allocate_command_buffers(&allocate_info) } {
            Ok(handles) => handles[0],
            Err(result) => {
                unsafe { device.handle.destroy_command_pool(pool, None) };

                return Err(command_buffer_error(result));
            }
        };

        device.name(pool, "command pool");
        device.name(handle, "command buffer");

        Ok(Self {
            device: device.duplicate("command buffer"),

            pool,
            handle,

            pending_images: Mutex::new(Vec::new()),
            pending_buffers: Mutex::new(Vec::new()),
        })
    }
}

impl CommandBuffer<VulkanRhi> for VulkanCommandBuffer {
    fn create(device: &Original<VulkanDevice>) -> Result<Self, CommandBufferError> {
        Self::create(device, &device.queues.graphics)
    }

    fn reset(&mut self) -> Result<(), CommandBufferError> {
        unsafe {
            self.device
                .handle
                .reset_command_pool(self.pool, CommandPoolResetFlags::empty())
        }
        .map_err(command_buffer_error)
    }

    fn begin(&mut self) -> Result<(), CommandBufferError> {
        let begin_info = CommandBufferBeginInfo::default()
            .flags(CommandBufferUsageFlags::ONE_TIME_SUBMIT);

        unsafe {
            self.device
                .handle
                .begin_command_buffer(self.handle, &begin_info)
        }
        .map_err(command_buffer_error)
    }

    fn end(&mut self) -> Result<(), CommandBufferError> {
        unsafe { self.device.handle.end_command_buffer(self.handle) }.map_err(command_buffer_error)
    }

    fn destroy(self) {
        unsafe { self.device.handle.destroy_command_pool(self.pool, None) };
    }
}
