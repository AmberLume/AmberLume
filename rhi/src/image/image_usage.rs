#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ImageUsage {
    pub color_attachment: bool,
    pub depth_attachment: bool,
    pub copy_destination: bool,
    pub upload: bool,
    pub sampled: bool,
    pub storage: bool,
}
