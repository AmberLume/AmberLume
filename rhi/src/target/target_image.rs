use crate::rhi::Rhi;
use utils::Original;

pub trait TargetImage<R: Rhi> {
    fn image(&self) -> &Original<R::Image>;
}
