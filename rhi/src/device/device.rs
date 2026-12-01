use crate::device::device_error::DeviceError;
use crate::rhi::Rhi;
use utils::Original;

pub trait Device<Backend: Rhi>: Sized {
    fn create(physical_device: &Original<Backend::PhysicalDevice>) -> Result<Self, DeviceError>;

    fn destroy(self) -> Result<(), DeviceError>;
}
