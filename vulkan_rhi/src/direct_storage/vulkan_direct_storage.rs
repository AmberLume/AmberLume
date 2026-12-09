use crate::buffer::vulkan_buffer::VulkanBuffer;
use crate::command::vulkan_command_buffer::VulkanCommandBuffer;
use crate::device::vulkan_device::VulkanDevice;
use crate::direct_storage::direct_storage_error::{
    buffer_direct_storage_error, command_buffer_direct_storage_error, device_direct_storage_error,
    direct_storage_error,
};
use crate::direct_storage::direct_storage_destination::DirectStorageDestination;
use crate::direct_storage::direct_storage_request::DirectStorageRequest;
use crate::direct_storage::direct_storage_worker::DirectStorageWorker;
use crate::image::vulkan_image::VulkanImage;
use crate::queue::vulkan_queue::VulkanQueue;
use crate::semaphore::timeline_semaphore::TimelineSemaphore;
use crate::vulkan_rhi::VulkanRhi;
use parking_lot::Mutex;
use rhi::{
    Buffer, BufferDescription, BufferUsage, CommandBuffer, DirectStorage, DirectStorageError,
    MemoryLocation, RhiSettings, WriteToken,
};
use std::mem::size_of_val;
use std::sync::mpsc::{Sender, channel};
use std::thread::{Builder, JoinHandle};
use utils::{Duplicate, Original};

pub struct VulkanDirectStorage {
    device: Duplicate<VulkanDevice>,

    staging: Original<VulkanBuffer>,

    issued: Mutex<u64>,
    requests: Sender<DirectStorageRequest>,

    semaphore: Original<TimelineSemaphore>,
    worker: JoinHandle<DirectStorageWorker>,
}

impl VulkanDirectStorage {
    pub const STAGING_ALIGNMENT: u64 = 16;

    fn send<T: Copy + 'static, D: AsRef<[T]> + Send + 'static>(
        &self,
        data: D,
        destination: DirectStorageDestination,
    ) -> Result<WriteToken, DirectStorageError> {
        let size = size_of_val(data.as_ref()) as u64;

        if size.next_multiple_of(Self::STAGING_ALIGNMENT) > self.staging.size() {
            return Err(DirectStorageError::ExceedsStaging {
                size,
                staging_size: self.staging.size(),
            });
        }

        let write = Box::new(move |staging: &VulkanBuffer, staging_offset: u64| {
            staging.write(staging_offset, data.as_ref())
        });

        let mut issued = self.issued.lock();

        *issued += 1;

        self.requests
            .send(DirectStorageRequest {
                write,
                size,

                destination,

                sequence: *issued,
            })
            .expect("The direct storage thread keeps its requests until it is destroyed");

        Ok(WriteToken { sequence: *issued })
    }
}

impl DirectStorage<VulkanRhi> for VulkanDirectStorage {
    fn create(
        device: &Original<VulkanDevice>,
        settings: RhiSettings,
    ) -> Result<Self, DirectStorageError> {
        let queue = match device.physical_device.queue_families.transfer {
            Some(family) => VulkanQueue::create(
                &device.handle,
                device.debug_utils.as_ref(),
                family,
                "transfer",
            ),
            None => device.queues.graphics.share(
                &device.handle,
                device.debug_utils.as_ref(),
                "transfer",
            ),
        }
        .map_err(device_direct_storage_error)?;

        let description = BufferDescription {
            size: settings.staging_size,
            usage: BufferUsage {
                storage: false,
                index: false,
                indirect: false,
                copy_source: true,
                copy_destination: false,
            },
            location: MemoryLocation::CpuToGpu,
        };

        let staging = match VulkanBuffer::create(device, description, "staging") {
            Ok(staging) => staging,
            Err(error) => {
                queue.destroy(&device.handle);

                return Err(buffer_direct_storage_error(error));
            }
        };

        let command_buffer = match VulkanCommandBuffer::create(device, &queue) {
            Ok(command_buffer) => command_buffer,
            Err(error) => {
                staging.destroy();
                queue.destroy(&device.handle);

                return Err(command_buffer_direct_storage_error(error));
            }
        };

        let semaphore = match TimelineSemaphore::create(
            &device.handle,
            device.debug_utils.as_ref(),
            "direct storage",
        ) {
            Ok(semaphore) => Original::create(semaphore),
            Err(error) => {
                command_buffer.destroy();
                staging.destroy();
                queue.destroy(&device.handle);

                return Err(device_direct_storage_error(error));
            }
        };

        let (requests, receiver) = channel();

        let staging = Original::create(staging);

        let worker = DirectStorageWorker {
            device: device.duplicate("direct storage worker"),
            queue,
            command_buffer,

            staging: staging.duplicate("direct storage worker"),
            staging_offset: 0,

            requests: receiver,
            copies: Vec::new(),

            semaphore: semaphore.duplicate("direct storage worker"),
            batch_end: 0,
        };

        let worker = Builder::new()
            .name("direct storage".into())
            .spawn(move || worker.flush())
            .expect("Failed to spawn the direct storage thread");

        Ok(Self {
            device: device.duplicate("direct storage"),

            staging,

            issued: Mutex::new(0),
            requests,

            semaphore,
            worker,
        })
    }

    fn write_buffer<T: Copy + 'static, D: AsRef<[T]> + Send + 'static>(
        &self,
        data: D,
        destination: &Duplicate<VulkanBuffer>,
        offset: u64,
    ) -> Result<WriteToken, DirectStorageError> {
        self.send(
            data,
            DirectStorageDestination::Buffer {
                buffer: destination.duplicate("direct storage"),
                offset,
            },
        )
    }

    fn write_image<T: Copy + 'static, D: AsRef<[T]> + Send + 'static>(
        &self,
        data: D,
        destination: &Original<VulkanImage>,
        mip_level: u32,
    ) -> Result<WriteToken, DirectStorageError> {
        self.send(
            data,
            DirectStorageDestination::Image {
                image: destination.duplicate("direct storage"),
                mip_level,
            },
        )
    }

    fn wait(&self, token: WriteToken) -> Result<(), DirectStorageError> {
        self.semaphore
            .wait(&self.device.handle, token.sequence)
            .map_err(direct_storage_error)
    }

    fn destroy(self) -> Result<(), DirectStorageError> {
        drop(self.requests);

        let worker = self
            .worker
            .join()
            .expect("The direct storage thread panicked");

        worker.destroy();
        self.staging.unwrap().destroy();
        self.semaphore.unwrap().destroy(&self.device.handle);

        Ok(())
    }
}
