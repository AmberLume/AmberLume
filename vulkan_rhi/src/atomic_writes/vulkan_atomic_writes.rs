use crate::atomic_writes::atomic_write_request::AtomicWriteRequest;
use crate::buffer::vulkan_buffer::VulkanBuffer;
use crate::command::vulkan_command_buffer::VulkanCommandBuffer;
use crate::device::vulkan_device::VulkanDevice;
use crate::direct_storage::direct_storage_error::buffer_direct_storage_error;
use crate::state::vulkan_buffer_state::VulkanBufferState;
use crate::vulkan_rhi::VulkanRhi;
use parking_lot::Mutex;
use rhi::{
    AtomicWrites, Buffer, BufferDescription, BufferUsage, DirectStorageError, MemoryLocation,
};
use std::mem::size_of_val;
use utils::{Duplicate, Original};

pub struct VulkanAtomicWrites {
    device: Duplicate<VulkanDevice>,

    staging: VulkanBuffer,

    requests: Mutex<Vec<AtomicWriteRequest>>,
}

impl VulkanAtomicWrites {
    pub const STAGING_SIZE: u64 = 2 << 20;
    pub const UPDATE_LIMIT: u64 = 65536;
}

impl AtomicWrites<VulkanRhi> for VulkanAtomicWrites {
    fn create(device: &Original<VulkanDevice>) -> Result<Self, DirectStorageError> {
        let description = BufferDescription {
            size: Self::STAGING_SIZE,
            usage: BufferUsage {
                storage: false,
                index: false,
                indirect: false,
                copy_source: false,
                copy_destination: false,
            },
            location: MemoryLocation::CpuToGpu,
        };

        let staging = VulkanBuffer::create(device, description, "atomic writes staging")
            .map_err(buffer_direct_storage_error)?;

        Ok(Self {
            device: device.duplicate("atomic writes"),

            staging,

            requests: Mutex::new(Vec::new()),
        })
    }

    fn write_buffer<T: Copy + 'static, D: AsRef<[T]> + Send + 'static>(
        &self,
        data: D,
        destination: &Duplicate<VulkanBuffer>,
        offset: u64,
    ) -> Result<(), DirectStorageError> {
        let size = size_of_val(data.as_ref()) as u64;

        if size > self.staging.size() {
            return Err(DirectStorageError::ExceedsStaging {
                size,
                staging_size: self.staging.size(),
            });
        }

        let write = Box::new(move |staging: &VulkanBuffer, staging_offset: u64| {
            staging.write(staging_offset, data.as_ref())
        });

        self.requests.lock().push(AtomicWriteRequest {
            write,
            size,

            destination: destination.duplicate("atomic writes"),
            offset,
        });

        Ok(())
    }

    fn flush(&self, command_buffer: &mut VulkanCommandBuffer) {
        let tracker = &self.device.resource_state_tracker;
        let staging = self
            .staging
            .allocation
            .mapped_ptr()
            .expect("Host-visible memory is mapped")
            .as_ptr()
            .cast::<u8>();

        for request in self.requests.lock().drain(..) {
            (request.write)(&self.staging, 0);

            tracker.transition_buffer(command_buffer, &request.destination, request.offset, request.size, VulkanBufferState::UPDATE);
            tracker.flush(command_buffer);

            for start in (0..request.size).step_by(Self::UPDATE_LIMIT as usize) {
                unsafe {
                    (self.device.handle.fp_v1_0().cmd_update_buffer)(
                        command_buffer.handle,
                        request.destination.handle,
                        request.offset + start,
                        (request.size - start).min(Self::UPDATE_LIMIT),
                        staging.add(start as usize).cast(),
                    )
                };
            }
        }
    }

    fn destroy(self) {
        self.staging.destroy();
    }
}
