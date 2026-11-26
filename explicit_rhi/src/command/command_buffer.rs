use crate::command::command_buffer_error::CommandBufferError;
use crate::explicit_rhi::ExplicitRhi;
use std::sync::Arc;

pub trait CommandBuffer<Rhi: ExplicitRhi>: Sized {
    fn create(device: &Arc<Rhi::Device>) -> Result<Self, CommandBufferError>;

    fn reset(&mut self) -> Result<(), CommandBufferError>;

    fn begin(&mut self) -> Result<(), CommandBufferError>;

    fn end(&mut self) -> Result<(), CommandBufferError>;

    fn destroy(self);
}
