use crate::device::physical_device_error::PhysicalDeviceError;
use crate::device::physical_device_kind::PhysicalDeviceKind;
use crate::explicit_rhi::ExplicitRhi;

pub trait PhysicalDevice<Rhi: ExplicitRhi> {
    fn name(&self) -> &str;

    fn kind(&self) -> PhysicalDeviceKind;

    fn supports_surface(&self, surface: &Rhi::RenderSurface) -> Result<bool, PhysicalDeviceError>;
}
