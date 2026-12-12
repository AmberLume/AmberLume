use crate::rhi::Rhi;
use bytemuck::Pod;

pub trait ComputePass<R: Rhi>: Sized {
    fn begin(command_buffer: &mut R::CommandBuffer) -> Self;

    fn bind_pipeline(&self, command_buffer: &mut R::CommandBuffer, pipeline: &R::ComputePipeline);

    fn push_constants<T: Pod>(&self, command_buffer: &mut R::CommandBuffer, pipeline: &R::ComputePipeline, data: &T);

    fn dispatch(&self, command_buffer: &mut R::CommandBuffer, x: u32, y: u32, z: u32);

    fn end(self, command_buffer: &mut R::CommandBuffer);
}
