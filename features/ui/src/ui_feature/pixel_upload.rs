use render::UiImageId;

pub(crate) struct PixelUpload<'frame> {
    pub(crate) id: UiImageId,
    pub(crate) offset: u64,
    pub(crate) rows: u32,
    pub(crate) pixels: &'frame [u8],
}
