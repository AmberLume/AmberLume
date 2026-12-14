use crate::device::device_error::DeviceError;
use crate::rhi::Rhi;
use crate::settings::rhi_settings::RhiSettings;
use utils::Original;

pub trait Device<R: Rhi>: Sized + Send + Sync {
    fn create(
        physical_device: &Original<R::PhysicalDevice>,
        settings: RhiSettings,
    ) -> Result<Self, DeviceError>;

    fn destroy(self) -> Result<(), DeviceError>;
}
