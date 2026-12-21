use crate::frame::frame_snapshot::FrameSnapshot;
use crate::settings::render_settings::RenderSettings;
use anyhow::Result;
use math::Extent2D;
use metric_store::MetricScope;
use surface::Surface;

pub trait Render {
    fn attach(&mut self, surface: &Surface) -> Result<()>;

    fn detach(&mut self) -> Result<()>;

    fn is_attached(&self) -> bool;

    fn resize(&mut self, size: Extent2D) -> Result<()>;

    fn update_settings(&mut self, settings: RenderSettings) -> Result<()>;

    fn render(&mut self, frame: FrameSnapshot, metric_scope: &mut MetricScope<'_>) -> Result<()>;

    fn write_metrics(&self, metric_scope: &mut MetricScope<'_>);

    fn destroy(self: Box<Self>) -> Result<()>;
}
