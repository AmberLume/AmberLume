use crate::ui::ui_image_id::UiImageId;
use math::Extent2D;
use rhi::Format;

#[derive(Clone)]
pub enum UiImageChange {
    Write {
        id: UiImageId,
        size: Extent2D,
        format: Format,
        pixels: Vec<u8>,
    },
    Remove {
        id: UiImageId,
    },
}
