use crate::explicit_rhi::ExplicitRhi;
use crate::frame::frame_error::FrameError;

pub trait Frame<Rhi: ExplicitRhi> {
    fn command_buffer(&mut self) -> &mut Rhi::CommandBuffer;

    fn submit(&mut self, image: &Rhi::TargetImage) -> Result<(), FrameError>;
}
