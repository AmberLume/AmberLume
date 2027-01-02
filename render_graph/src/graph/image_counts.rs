#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ImageCounts {
    pub textures: u32,
    pub sampled: u32,
    pub storage: u32,
}
