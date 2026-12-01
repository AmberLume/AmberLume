use crate::device::physical_device_error::PhysicalDeviceError;
use crate::device::physical_device_kind::PhysicalDeviceKind;
use crate::rhi::Rhi;

pub trait PhysicalDevice<Backend: Rhi> {
    fn name(&self) -> &str;

    fn kind(&self) -> PhysicalDeviceKind;

    fn supports_surface(&self, surface: &Backend::RenderSurface) -> Result<bool, PhysicalDeviceError>;
}
