use crate::explicit_rhi::ExplicitRhi;
use crate::window::surface_error::SurfaceError;
use crate::window::window::Window;

pub trait Surface<Rhi: ExplicitRhi>: Sized {
    fn create(rhi: &Rhi, window: Window) -> Result<Self, SurfaceError>;

    fn destroy(self);
}
