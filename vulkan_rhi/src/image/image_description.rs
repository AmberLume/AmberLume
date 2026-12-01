use math::Extent2D;
use rhi::Format;

pub(crate) struct ImageDescription {
    pub format: Format,
    pub extent: Extent2D,
    pub mip_levels: u32,
    pub array_layers: u32,
}
