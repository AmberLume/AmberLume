use crate::rhi::Rhi;
use math::Extent2D;

pub trait RenderSurface<Backend: Rhi>: Sized {
    fn size(&self) -> Extent2D;

    fn resize(&mut self, size: Extent2D);

    fn destroy(self);
}
