#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    Bgra8UnormSrgb,
    Rgba8UnormSrgb,
    D32Float,
    Bc7Unorm,
    Bc7Srgb,
    Astc4x4Unorm,
    Astc4x4Srgb,
}
