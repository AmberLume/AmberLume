use crate::device::vulkan_device::VulkanDevice;
use crate::semaphore::binary_semaphore::BinarySemaphore;
use ash::vk::Semaphore;
use rhi::DeviceError;
use rollback::rollback;

pub(crate) struct AcquireSemaphoreRing {
    semaphores: Vec<BinarySemaphore>,
    next: usize,
}

impl AcquireSemaphoreRing {
    #[rollback]
    pub fn create(device: &VulkanDevice) -> Result<Self, DeviceError> {
        let count = device.physical_device.instance.frames_in_flight + 1;

        let semaphores: Vec<BinarySemaphore> = (0..count).map(|index| {
            rollback!(
                BinarySemaphore::create(
                    &device.handle,
                    device.debug_utils.as_ref(),
                    &format!("acquire semaphore {}", index),
                )?,
                |semaphore| semaphore.destroy(&device.handle),
            )
        }).collect();

        Ok(Self {
            semaphores,
            next: 0,
        })
    }

    pub fn next(&self) -> Semaphore {
        self.semaphores[self.next].handle
    }

    pub fn advance(&mut self) {
        self.next = (self.next + 1) % self.semaphores.len();
    }

    pub fn destroy(self, device: &VulkanDevice) {
        for semaphore in self.semaphores {
            semaphore.destroy(&device.handle);
        }
    }
}
