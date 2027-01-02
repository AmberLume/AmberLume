use rhi::Format;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RenderFormats {
    pub target: Format,
    pub depth: Format,
    pub normal: Format,
    pub shadow_map: Format,
    pub shadow: Format,
}
