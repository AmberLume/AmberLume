#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    Bgra8UnormSrgb,
    Rgba8UnormSrgb,
    R8Unorm,
    R16Float,
    Rgba16Float,
    D16Unorm,
    D32Float,
    Bc7Unorm,
    Bc7Srgb,
    Astc4x4Unorm,
    Astc4x4Srgb,
}
