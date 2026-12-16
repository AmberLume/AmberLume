use crate::ui_feature::ui_image::UiImage;
use rhi::Rhi;

pub(crate) struct RetiredImage<R: Rhi> {
    pub(crate) image: UiImage<R>,
    pub(crate) frame_number: u64,
}
