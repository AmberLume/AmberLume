#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BindlessLimits {
    pub samplers: u32,
    pub sampled_images: u32,
    pub storage_images: u32,
}
