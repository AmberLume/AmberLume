use crate::settings::present_mode::PresentMode;
use crate::settings::render_formats::RenderFormats;
use crate::settings::shadow_settings::ShadowSettings;
use render_graph::{GraphSettings, ImageCounts};
use resource_buffers::ResourceBufferLimits;
use rhi::RhiSettings;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RenderSettings {
    pub present_mode: PresentMode,
    pub hdr: bool,
    pub render_scale: f32,
    pub anisotropy: f32,
    pub draws: u32,
    pub compute_group_size: u32,
    pub gpu_timestamp_count: u32,

    pub rhi: RhiSettings,
    pub graph: GraphSettings,
    pub limits: ResourceBufferLimits,
    pub images: ImageCounts,
    pub formats: RenderFormats,
    pub shadows: ShadowSettings,
}
