use crate::device::device_error::DeviceError;
use crate::explicit_rhi::ExplicitRhi;

pub trait Device<Rhi: ExplicitRhi>: Sized {
    fn create(physical_device: &Rhi::PhysicalDevice) -> Result<Self, DeviceError>;

    fn destroy(self) -> Result<(), DeviceError>;
}
