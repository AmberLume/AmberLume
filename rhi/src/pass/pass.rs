use crate::pass::color_attachment::ColorAttachment;
use crate::pass::depth_attachment::DepthAttachment;
use crate::push_constants::push_constants::PushConstants;
use crate::rhi::Rhi;
use math::{Extent2D, Offset2D};

pub trait Pass<R: Rhi>: Sized {
    fn create() -> Self;

    fn begin(
        &self,
        command_buffer: &mut R::CommandBuffer,
        colors: &[ColorAttachment<R>],
        depth: Option<DepthAttachment<R>>,
    );

    fn set_viewport(
        &self,
        command_buffer: &mut R::CommandBuffer,
        offset: Offset2D,
        extent: Extent2D,
        min_depth: f32,
        max_depth: f32,
    );

    fn set_scissor(&self, command_buffer: &mut R::CommandBuffer, offset: Offset2D, extent: Extent2D);

    fn bind_pipeline(&self, command_buffer: &mut R::CommandBuffer, pipeline: &R::Pipeline);

    fn push_constants<P: PushConstants<R>>(&self, command_buffer: &mut R::CommandBuffer, push_constants: &P);

    fn bind_index_buffer(&self, command_buffer: &mut R::CommandBuffer, buffer: &R::Buffer, offset: u64);

    fn draw(
        &self,
        command_buffer: &mut R::CommandBuffer,
        vertex_count: u32,
        instance_count: u32,
        first_vertex: u32,
        first_instance: u32,
    );

    fn draw_indexed(
        &self,
        command_buffer: &mut R::CommandBuffer,
        index_count: u32,
        instance_count: u32,
        first_index: u32,
        vertex_offset: i32,
        first_instance: u32,
    );

    fn draw_indexed_indirect_count(
        &self,
        command_buffer: &mut R::CommandBuffer,
        commands: &R::Buffer,
        commands_offset: u64,
        count: &R::Buffer,
        count_offset: u64,
        max_draw_count: u32,
    );

    fn end(self, command_buffer: &mut R::CommandBuffer);
}
