use rhi::Format;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RenderFormats {
    pub target: Format,
    pub depth: Format,
}
