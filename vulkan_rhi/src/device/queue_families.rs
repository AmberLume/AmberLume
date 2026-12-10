use crate::instance::vulkan_instance::VulkanInstance;
use ash::vk::{PhysicalDevice, QueueFlags};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct QueueFamilies {
    pub graphics: u32,
    pub compute: Option<u32>,
    pub transfer: Option<u32>,
}

impl QueueFamilies {
    pub fn find(instance: &VulkanInstance, physical_device: PhysicalDevice) -> Option<Self> {
        let properties = unsafe {
            instance.instance.handle.get_physical_device_queue_family_properties(physical_device)
        };

        let mut graphics = None;
        let mut compute = None;
        let mut transfer = None;

        for (index, family) in properties.iter().enumerate() {
            let index = index as u32;

            let is_graphics = family.queue_flags.contains(QueueFlags::GRAPHICS);
            let is_compute = family.queue_flags.contains(QueueFlags::COMPUTE);
            let is_transfer = family.queue_flags.contains(QueueFlags::TRANSFER);

            if is_graphics && graphics.is_none() {
                graphics = Some(index);
            }

            if is_compute && !is_graphics && compute.is_none() {
                compute = Some(index);
            }

            if is_transfer && !is_graphics && transfer.is_none() {
                transfer = Some(index);
            }
        }

        Some(Self {
            graphics: graphics?,
            compute,
            transfer,
        })
    }

    pub fn unique(&self) -> Vec<u32> {
        let mut families = vec![self.graphics];

        for family in [self.compute, self.transfer].into_iter().flatten() {
            if !families.contains(&family) {
                families.push(family);
            }
        }

        families
    }
}
