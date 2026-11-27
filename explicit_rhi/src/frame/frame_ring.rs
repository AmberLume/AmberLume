use crate::explicit_rhi::ExplicitRhi;
use crate::frame::frame_error::FrameError;
use utils::Original;

pub trait FrameRing<Rhi: ExplicitRhi>: Sized {
    fn create(device: &Original<Rhi::Device>) -> Result<Self, FrameError>;

    fn acquire_next(&mut self) -> Result<&mut Rhi::Frame, FrameError>;

    fn destroy(self) -> Result<(), FrameError>;
}
