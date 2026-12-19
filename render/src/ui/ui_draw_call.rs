use crate::ui::clip_area::ClipArea;
use crate::ui::ui_paint::UiPaint;

pub struct UiDrawCall {
    pub index_count: u32,
    pub index_offset: u32,
    pub vertex_offset: u32,

    pub clip: Option<ClipArea>,

    pub paint: UiPaint,
}
