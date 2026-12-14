use crate::buffer::vulkan_buffer::VulkanBuffer;
use crate::command::vulkan_command_buffer::VulkanCommandBuffer;
use crate::device::vulkan_device::VulkanDevice;
use crate::direct_storage::direct_storage_copy::DirectStorageCopy;
use crate::direct_storage::direct_storage_destination::DirectStorageDestination;
use crate::direct_storage::direct_storage_request::DirectStorageRequest;
use crate::direct_storage::vulkan_direct_storage::VulkanDirectStorage;
use crate::format::vulkan_format_block::vulkan_format_block;
use crate::queue::vulkan_queue::VulkanQueue;
use crate::semaphore::timeline_semaphore::TimelineSemaphore;
use crate::state::vulkan_image_state::VulkanImageState;
use rhi::{Buffer, CommandBuffer, Image};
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
        let data = (*request.data).as_ref();

        match &request.destination {
            DirectStorageDestination::Buffer { buffer, offset } => {
                let size = data.len() as u64;
                let mut start = 0;

                while start < size {
                    let room = self.staging.size().saturating_sub(self.staging_offset);

                    if room == 0 {
                        self.submit();

                        continue;
                    }

                    let end = size.min(start + room);

                    self.staging.write(self.staging_offset, &data[start as usize..end as usize]);

                    self.copies.push(DirectStorageCopy {
                        staging_offset: self.staging_offset,
                        size: end - start,

                        destination: DirectStorageDestination::Buffer {
                            buffer: buffer.duplicate("direct storage"),
                            offset: offset + start,
                        },
                    });

                    self.staging_offset = (self.staging_offset + end - start)
                        .next_multiple_of(VulkanDirectStorage::STAGING_ALIGNMENT);
                    start = end;
                }
            }
            DirectStorageDestination::Image { image, mip_level, rows } => {
                let block = vulkan_format_block(image.format());
                let width = (image.size().width >> mip_level).max(1);
                let row_size = width.div_ceil(block.width) as u64 * block.size;
                let layers = image.subresource_range.layer_count as u64;
                let layer_size = (rows.end - rows.start).div_ceil(block.height) as u64 * row_size;

                let mut row = rows.start;

                while row < rows.end {
                    let room = self.staging.size().saturating_sub(self.staging_offset);
                    let left = (rows.end - row).div_ceil(block.height) as u64;
                    let block_rows = left.min(room / (layers * row_size));

                    if block_rows == 0 {
                        assert!(
                            self.staging_offset > 0,
                            "A row of {} layers of {} bytes does not fit the staging buffer of {} bytes",
                            layers,
                            row_size,
                            self.staging.size()
                        );

                        self.submit();

                        continue;
                    }

                    let end = rows.end.min(row + block_rows as u32 * block.height);
                    let start = (row - rows.start) as u64 / block.height as u64 * row_size;
                    let size = block_rows * row_size;

                    for layer in 0..layers {
                        let source = (layer * layer_size + start) as usize;

                        self.staging.write(self.staging_offset + layer * size, &data[source..source + size as usize]);
                    }

                    self.copies.push(DirectStorageCopy {
                        staging_offset: self.staging_offset,
                        size: layers * size,

                        destination: DirectStorageDestination::Image {
                            image: image.duplicate("direct storage"),
                            mip_level: *mip_level,
                            rows: row..end,
                        },
                    });

                    self.staging_offset = (self.staging_offset + layers * size)
                        .next_multiple_of(VulkanDirectStorage::STAGING_ALIGNMENT);
                    row = end;
                }
            }
        }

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
                DirectStorageDestination::Image { image, mip_level, rows } => {
                    self.staging.copy_to_image(
                        &mut self.command_buffer,
                        copy.staging_offset,
                        image,
                        *mip_level,
                        rows.clone(),
                    );

                    if rows.end == (image.size().height >> mip_level).max(1) {
                        self.device.resource_state_tracker.transition_image(
                            &self.command_buffer,
                            image,
                            *mip_level..*mip_level + 1,
                            VulkanImageState::UPLOADED,
                        );
                    }
                }
            }
        }

        self.device.resource_state_tracker.flush(&self.command_buffer);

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
