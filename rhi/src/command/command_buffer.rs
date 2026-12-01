use crate::command::command_buffer_error::CommandBufferError;
use crate::rhi::Rhi;
use utils::Original;

pub trait CommandBuffer<R: Rhi>: Sized {
    fn create(device: &Original<R::Device>) -> Result<Self, CommandBufferError>;

    fn reset(&mut self) -> Result<(), CommandBufferError>;

    fn begin(&mut self) -> Result<(), CommandBufferError>;

    fn end(&mut self) -> Result<(), CommandBufferError>;

    fn destroy(self);
}
