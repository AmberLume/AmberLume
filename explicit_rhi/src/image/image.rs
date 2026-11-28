use crate::explicit_rhi::ExplicitRhi;
use crate::format::format::Format;
use math::Extent2D;

pub trait Image<Rhi: ExplicitRhi> {
    fn size(&self) -> Extent2D;

    fn format(&self) -> Format;
}
