use crate::frame::frame_error::FrameError;
use crate::rhi::Rhi;
use utils::Original;

pub trait Frame<Backend: Rhi>: Sized {
    fn create(device: &Original<Backend::Device>) -> Result<Self, FrameError>;

    fn reset(&mut self) -> Result<(), FrameError>;

    fn command_buffer(&mut self) -> &mut Backend::CommandBuffer;

    fn submit(&mut self, image: &Backend::TargetImage) -> Result<(), FrameError>;

    fn destroy(self) -> Result<(), FrameError>;
}
