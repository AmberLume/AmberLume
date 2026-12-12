use crate::device::physical_device_error::PhysicalDeviceError;
use crate::device::physical_device_kind::PhysicalDeviceKind;
use crate::rhi::Rhi;

pub trait PhysicalDevice<R: Rhi> {
    fn name(&self) -> &str;

    fn kind(&self) -> PhysicalDeviceKind;

    fn supports_surface(&self, surface: &R::RenderSurface) -> Result<bool, PhysicalDeviceError>;

    fn supports_draw_indirect_count(&self) -> bool;
}
