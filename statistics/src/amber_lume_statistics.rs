use std::sync::Arc;
use gpu::FrameProfile;
use pipeline_store::PipelineStatistics;
use resource_store::ResourcesStatistics;
use crate::render_statistics::RenderStatistics;

pub struct AmberLumeStatistics {
    pub frame_profile: Arc<FrameProfile>,
    pub resources: ResourcesStatistics,
    pub pipelines: PipelineStatistics,
    pub render: RenderStatistics,
    pub ray_tracing_supported: bool,
}
