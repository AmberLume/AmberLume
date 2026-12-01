use crate::frame::frame_error::FrameError;
use crate::rhi::Rhi;
use utils::Original;

pub trait FrameRing<R: Rhi>: Sized {
    fn create(device: &Original<R::Device>) -> Result<Self, FrameError>;

    fn acquire_next(&mut self) -> Result<&mut R::Frame, FrameError>;

    fn destroy(self) -> Result<(), FrameError>;
}
