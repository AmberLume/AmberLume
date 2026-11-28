use crate::command::command_buffer_error::CommandBufferError;
use crate::explicit_rhi::ExplicitRhi;
use utils::Original;

pub trait CommandBuffer<Rhi: ExplicitRhi>: Sized {
    fn create(device: &Original<Rhi::Device>) -> Result<Self, CommandBufferError>;

    fn reset(&mut self) -> Result<(), CommandBufferError>;

    fn begin(&mut self) -> Result<(), CommandBufferError>;

    fn end(&mut self) -> Result<(), CommandBufferError>;

    fn destroy(self);
}
