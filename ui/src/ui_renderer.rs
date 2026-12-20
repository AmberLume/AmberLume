use input::InputHandler;
use metric_store::MetricSnapshot;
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
        metric_snapshot: &MetricSnapshot,
        picked_entity: Option<u32>,
    );
}
