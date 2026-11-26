use crate::explicit_rhi::ExplicitRhi;
use crate::state::image_state::ImageState;

pub trait ResourceStateTracker<Rhi: ExplicitRhi>: Sized {
    fn create() -> Self;

    fn register(&self, image: &Rhi::Image, state: ImageState);

    fn transition(&self, image: &Rhi::Image, state: ImageState);

    fn flush(&self, command_buffer: &mut Rhi::CommandBuffer);

    fn forget(&self, image: &Rhi::Image);
}
