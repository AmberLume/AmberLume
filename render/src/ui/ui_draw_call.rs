use crate::ui::clip_area::ClipArea;
use crate::ui::ui_image_id::UiImageId;

#[derive(Clone)]
pub struct UiDrawCall {
    pub index_count: usize,
    pub index_offset: usize,
    pub vertex_offset: usize,

    pub clip: Option<ClipArea>,

    pub image: Option<UiImageId>,
}
