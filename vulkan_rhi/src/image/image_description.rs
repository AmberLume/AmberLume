use explicit_rhi::Format;
use math::Extent2D;

pub(crate) struct ImageDescription {
    pub format: Format,
    pub extent: Extent2D,
    pub mip_levels: u32,
    pub array_layers: u32,
}
