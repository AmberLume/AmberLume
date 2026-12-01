use crate::rhi::Rhi;

pub trait TargetImage<Backend: Rhi> {
    fn image(&self) -> &Backend::Image;
}
