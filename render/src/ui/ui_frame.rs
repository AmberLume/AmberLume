use crate::ui::ui_draw_call::UiDrawCall;
use crate::ui::ui_vertex::UiVertex;

pub struct UiFrame {
    pub indices: Vec<u32>,
    pub vertices: Vec<UiVertex>,

    pub draw_calls: Vec<UiDrawCall>,
}
