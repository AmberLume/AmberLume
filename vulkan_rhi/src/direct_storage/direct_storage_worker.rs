use crate::buffer::vulkan_buffer::VulkanBuffer;
use crate::command::vulkan_command_buffer::VulkanCommandBuffer;
use crate::device::vulkan_device::VulkanDevice;
use crate::direct_storage::direct_storage_copy::DirectStorageCopy;
use crate::direct_storage::direct_storage_destination::DirectStorageDestination;
use crate::direct_storage::direct_storage_request::DirectStorageRequest;
use crate::direct_storage::vulkan_direct_storage::VulkanDirectStorage;
use crate::queue::vulkan_queue::VulkanQueue;
use crate::semaphore::timeline_semaphore::TimelineSemaphore;
use rhi::{Buffer, CommandBuffer};
use std::sync::mpsc::Receiver;
use utils::Duplicate;

pub(crate) struct DirectStorageWorker {
    pub device: Duplicate<VulkanDevice>,
    pub queue: VulkanQueue,
    pub command_buffer: VulkanCommandBuffer,

    pub staging: Duplicate<VulkanBuffer>,
    pub staging_offset: u64,

    pub requests: Receiver<DirectStorageRequest>,
    pub copies: Vec<DirectStorageCopy>,

    pub semaphore: Duplicate<TimelineSemaphore>,
    pub batch_end: u64,
}

impl DirectStorageWorker {
    pub fn flush(mut self) -> Self {
        while let Ok(first_request) = self.requests.recv() {
            self.handle(first_request);

            while let Ok(request) = self.requests.try_recv() {
                self.handle(request);
            }

            self.submit();
        }

        self
    }

    fn handle(&mut self, request: DirectStorageRequest) {
        let reserved_size = request
            .size
            .next_multiple_of(VulkanDirectStorage::STAGING_ALIGNMENT);

        if reserved_size > self.staging.size() - self.staging_offset {
            self.submit();
        }

        let staging_offset = self.staging_offset;
        self.staging_offset += reserved_size;

        (request.write)(&self.staging, staging_offset);

        self.copies.push(DirectStorageCopy {
            staging_offset,
            size: request.size,

            destination: request.destination,
        });

        self.batch_end = request.sequence;
    }

    fn submit(&mut self) {
        self.command_buffer
            .reset()
            .expect("Failed to reset the direct storage command buffer");
        self.command_buffer
            .begin()
            .expect("Failed to begin the direct storage command buffer");

        for copy in &self.copies {
            match &copy.destination {
                DirectStorageDestination::Buffer { buffer, offset } => self.staging.copy(
                    &mut self.command_buffer,
                    copy.staging_offset,
                    copy.size,
                    buffer,
                    *offset,
                ),
                DirectStorageDestination::Image { image, mip_level } => self.staging.copy_to_image(
                    &mut self.command_buffer,
                    copy.staging_offset,
                    image,
                    *mip_level,
                ),
            }
        }

        self.command_buffer
            .end()
            .expect("Failed to end the direct storage command buffer");

        let value = self
            .queue
            .submit(&self.device, &self.command_buffer, &[], None)
            .expect("Failed to submit the direct storage copies");

        self.queue
            .wait(&self.device, value)
            .expect("Failed to wait for the direct storage copies");

        self.copies.clear();
        self.staging_offset = 0;

        self.semaphore
            .signal(&self.device.handle, self.batch_end)
            .expect("Failed to signal the direct storage semaphore");
    }

    pub fn destroy(self) {
        self.command_buffer.destroy();
        self.queue.destroy(&self.device.handle);
    }
}
