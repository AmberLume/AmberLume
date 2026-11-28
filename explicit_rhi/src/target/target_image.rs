use crate::explicit_rhi::ExplicitRhi;

pub trait TargetImage<Rhi: ExplicitRhi> {
    fn image(&self) -> &Rhi::Image;
}
