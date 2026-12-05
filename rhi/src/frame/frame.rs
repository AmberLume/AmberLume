use crate::frame::frame_error::FrameError;
use crate::rhi::Rhi;
use utils::Original;

pub trait Frame<R: Rhi>: Sized {
    fn create(device: &Original<R::Device>, index: u32) -> Result<Self, FrameError>;

    fn index(&self) -> u32;

    fn reset(&mut self) -> Result<(), FrameError>;

    fn command_buffer(&mut self) -> &mut R::CommandBuffer;

    fn submit(&mut self, image: &R::TargetImage) -> Result<(), FrameError>;

    fn destroy(self) -> Result<(), FrameError>;
}
