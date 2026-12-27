use ash::vk::{Buffer, DeviceSize};

pub(crate) struct VulkanTimestampDestination {
    pub buffer: Buffer,
    pub offset: DeviceSize,
}
