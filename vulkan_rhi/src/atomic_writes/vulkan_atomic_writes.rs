use crate::atomic_writes::atomic_write_request::AtomicWriteRequest;
use crate::buffer::vulkan_buffer::VulkanBuffer;
use crate::command::vulkan_command_buffer::VulkanCommandBuffer;
use crate::device::vulkan_device::VulkanDevice;
use crate::state::vulkan_buffer_state::VulkanBufferState;
use crate::vulkan_rhi::VulkanRhi;
use parking_lot::Mutex;
use rhi::{AtomicWrites, DirectStorageError};
use utils::{Duplicate, Original};

pub struct VulkanAtomicWrites {
    device: Duplicate<VulkanDevice>,

    requests: Mutex<Vec<AtomicWriteRequest>>,
}

impl VulkanAtomicWrites {
    pub const UPDATE_LIMIT: usize = 65536;
}

impl AtomicWrites<VulkanRhi> for VulkanAtomicWrites {
    fn create(device: &Original<VulkanDevice>) -> Result<Self, DirectStorageError> {
        Ok(Self {
            device: device.duplicate("atomic writes"),

            requests: Mutex::new(Vec::new()),
        })
    }

    fn write_buffer<D: AsRef<[u8]> + Send + 'static>(
        &self,
        data: D,
        destination: &Duplicate<VulkanBuffer>,
        offset: u64,
    ) {
        self.requests.lock().push(AtomicWriteRequest {
            data: Box::new(data),

            destination: destination.duplicate("atomic writes"),
            offset,
        });
    }

    fn flush(&self, command_buffer: &mut VulkanCommandBuffer) {
        let tracker = &self.device.resource_state_tracker;

        for request in self.requests.lock().drain(..) {
            let data = (*request.data).as_ref();

            tracker.transition_buffer(command_buffer, &request.destination, request.offset, data.len() as u64, VulkanBufferState::UPDATE);
            tracker.flush(command_buffer);

            for (index, piece) in data.chunks(Self::UPDATE_LIMIT).enumerate() {
                unsafe {
                    self.device.handle.cmd_update_buffer(
                        command_buffer.handle,
                        request.destination.handle,
                        request.offset + (index * Self::UPDATE_LIMIT) as u64,
                        piece,
                    )
                };
            }
        }
    }

    fn destroy(self) {}
}
