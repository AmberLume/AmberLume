use crate::resource_scope::buffer_slice_scope::BufferSliceScope;
use crate::resource_scope::image_scope::ImageScope;
use crate::resource_scope::readback_scope::ReadbackScope;
use metric_store::MetricScope;
use rhi::Rhi;

pub struct FeatureContext<'frame, R: Rhi, S> {
    pub command_buffer: &'frame mut R::CommandBuffer,

    pub image_scope: &'frame ImageScope<R>,
    pub buffer_slice_scope: &'frame BufferSliceScope<R>,
    pub readback_scope: &'frame mut ReadbackScope<R>,
    pub timeline_scope: &'frame mut R::TimelineScope,

    pub snapshot: &'frame S,

    pub metric_scope: MetricScope<'frame>,
}
