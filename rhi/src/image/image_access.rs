#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImageAccess {
    GraphicsRead,
    ComputeRead,
    ComputeWrite,
}
