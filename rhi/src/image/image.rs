use crate::format::format::Format;
use crate::rhi::Rhi;
use math::Extent2D;

pub trait Image<Backend: Rhi> {
    fn size(&self) -> Extent2D;

    fn format(&self) -> Format;
}
