use crate::resource_scope::buffer_slice_scope::BufferSliceScope;
use crate::resource_scope::image_scope::ImageScope;
use render::FrameSnapshot;
use rhi::Rhi;

pub struct Context<'frame, R: Rhi> {
    pub command_buffer: &'frame mut R::CommandBuffer,

    pub image_scope: &'frame ImageScope<R>,
    pub buffer_slice_scope: &'frame BufferSliceScope<R>,

    pub snapshot: &'frame FrameSnapshot,
}
