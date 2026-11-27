use crate::explicit_rhi::ExplicitRhi;
use crate::frame::frame_error::FrameError;
use utils::Original;

pub trait Frame<Rhi: ExplicitRhi>: Sized {
    fn create(device: &Original<Rhi::Device>) -> Result<Self, FrameError>;

    fn reset(&mut self) -> Result<(), FrameError>;

    fn command_buffer(&mut self) -> &mut Rhi::CommandBuffer;

    fn submit(&mut self, image: &Rhi::TargetImage) -> Result<(), FrameError>;

    fn destroy(self) -> Result<(), FrameError>;
}
