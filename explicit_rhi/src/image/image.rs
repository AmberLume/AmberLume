use crate::explicit_rhi::ExplicitRhi;
use crate::extent::extent_2d::Extent2D;
use crate::format::format::Format;

pub trait Image<Rhi: ExplicitRhi> {
    fn size(&self) -> Extent2D;

    fn format(&self) -> Format;
}
