use crate::push_constants::push_constants::PushConstants;
use crate::rhi::Rhi;

pub trait ComputePass<R: Rhi>: Sized {
    fn create() -> Self;

    fn begin(&self, command_buffer: &mut R::CommandBuffer);

    fn bind_pipeline(&self, command_buffer: &mut R::CommandBuffer, pipeline: &R::ComputePipeline);

    fn push_constants<P: PushConstants<R>>(&self, command_buffer: &mut R::CommandBuffer, push_constants: &P);

    fn dispatch(&self, command_buffer: &mut R::CommandBuffer, x: u32, y: u32, z: u32);

    fn end(self, command_buffer: &mut R::CommandBuffer);
}
