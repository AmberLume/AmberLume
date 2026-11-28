use crate::device::device_error::DeviceError;
use crate::explicit_rhi::ExplicitRhi;
use utils::Original;

pub trait Device<Rhi: ExplicitRhi>: Sized {
    fn create(physical_device: &Original<Rhi::PhysicalDevice>) -> Result<Self, DeviceError>;

    fn resource_state_tracker(&self) -> &Rhi::ResourceStateTracker;

    fn destroy(self) -> Result<(), DeviceError>;
}
