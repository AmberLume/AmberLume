use crate::device::vulkan_device::VulkanDevice;
use ash::prelude::VkResult;
use ash::vk::{Semaphore, SemaphoreCreateInfo};

pub(crate) struct AcquireSemaphoreRing {
    semaphores: Vec<Semaphore>,
    next: usize,
}

impl AcquireSemaphoreRing {
    pub fn create(device: &VulkanDevice) -> VkResult<Self> {
        let count = device.physical_device.instance.frames_in_flight + 1;
        let create_info = SemaphoreCreateInfo::default();

        let mut semaphores = Vec::with_capacity(count as usize);

        for index in 0..count {
            match unsafe { device.handle.create_semaphore(&create_info, None) } {
                Ok(semaphore) => {
                    device.name(semaphore, &format!("acquire semaphore {}", index));

                    semaphores.push(semaphore);
                }
                Err(result) => {
                    for semaphore in semaphores {
                        unsafe { device.handle.destroy_semaphore(semaphore, None) };
                    }

                    return Err(result);
                }
            }
        }

        Ok(Self {
            semaphores,
            next: 0,
        })
    }

    pub fn next(&self) -> Semaphore {
        self.semaphores[self.next]
    }

    pub fn advance(&mut self) {
        self.next = (self.next + 1) % self.semaphores.len();
    }

    pub fn destroy(self, device: &VulkanDevice) {
        for semaphore in self.semaphores {
            unsafe { device.handle.destroy_semaphore(semaphore, None) };
        }
    }
}
