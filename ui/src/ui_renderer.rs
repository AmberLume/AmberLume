use input::InputHandler;
use statistics::MetricSnapshots;
use settings::EngineSettingsHandler;
use statistics::AmberLumeStatistics;
use crate::ui_context::UiContext;

pub trait UiRenderer {
    fn render(
        &self,
        context: &UiContext,
        input: &mut InputHandler,
        settings_handler: &EngineSettingsHandler,
        statistics: &AmberLumeStatistics,
        metric_snapshots: &MetricSnapshots,
        picked_entity: Option<u32>,
    );
}
