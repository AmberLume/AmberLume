use crate::format::format::Format;
use crate::image::image_usage::ImageUsage;
use math::Extent2D;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ImageDescription {
    pub format: Format,
    pub extent: Extent2D,
    pub usage: ImageUsage,
    pub mip_levels: u32,
    pub array_layers: u32,
}
