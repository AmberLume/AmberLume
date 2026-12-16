use crate::ui::ui_draw_layer::UiDrawLayer;
use crate::ui::ui_image_change::UiImageChange;
use crate::ui::ui_vertex::UiVertex;

#[derive(Clone)]
pub struct UiFrame {
    pub indices: Vec<u32>,
    pub vertices: Vec<UiVertex>,

    pub draw_layers: Vec<UiDrawLayer>,

    pub image_changes: Vec<UiImageChange>,
}
