use crate::device::device_error::DeviceError;
use crate::rhi::Rhi;
use utils::Original;

pub trait Device<R: Rhi>: Sized {
    fn create(physical_device: &Original<R::PhysicalDevice>) -> Result<Self, DeviceError>;

    fn destroy(self) -> Result<(), DeviceError>;
}
