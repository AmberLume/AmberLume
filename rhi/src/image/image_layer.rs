use crate::rhi::Rhi;

pub trait ImageLayer<R: Rhi> {
    fn mips(&self) -> &[R::ImageMip];
}
