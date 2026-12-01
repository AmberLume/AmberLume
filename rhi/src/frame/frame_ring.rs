use crate::frame::frame_error::FrameError;
use crate::rhi::Rhi;
use utils::Original;

pub trait FrameRing<Backend: Rhi>: Sized {
    fn create(device: &Original<Backend::Device>) -> Result<Self, FrameError>;

    fn acquire_next(&mut self) -> Result<&mut Backend::Frame, FrameError>;

    fn destroy(self) -> Result<(), FrameError>;
}
