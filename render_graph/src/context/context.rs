use crate::resource_scope::image_resource_scope::ImageResourceScope;
use render::FrameSnapshot;
use rhi::Rhi;

pub struct Context<'frame, R: Rhi> {
    pub command_buffer: &'frame mut R::CommandBuffer,
    pub image: &'frame ImageResourceScope<R>,

    pub snapshot: &'frame FrameSnapshot,
}
