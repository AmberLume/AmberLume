use input::InputHandler;
use metric_store::MetricSnapshot;
use settings::EngineSettingsHandler;
use statistics::AmberLumeStatistics;
use crate::theme::Theme;

pub trait UiFragmentState {
    fn render(
        &mut self,
        theme: &Theme,
        input: &mut InputHandler,
        settings_handler: &EngineSettingsHandler,
        statistics: &AmberLumeStatistics,
        metric_snapshot: &MetricSnapshot,
        picked_entity: Option<u32>,
    );
}
