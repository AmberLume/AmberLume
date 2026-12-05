use crate::virtual_image::image_size::ImageSize;
use rhi::{Format, ImageUsage};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ImageBlueprint {
    pub size: ImageSize,
    pub format: Format,
    pub usage: ImageUsage,
    pub mip_levels: u32,
    pub array_layers: u32,
}
