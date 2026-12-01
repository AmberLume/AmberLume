use crate::explicit_rhi::ExplicitRhi;
use math::Extent2D;

pub trait RenderSurface<Rhi: ExplicitRhi>: Sized {
    fn size(&self) -> Extent2D;

    fn resize(&mut self, size: Extent2D);

    fn destroy(self);
}
