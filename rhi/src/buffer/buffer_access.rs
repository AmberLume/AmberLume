#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BufferAccess {
    ComputeRead,
    ComputeWrite,
    GraphicsRead,
    IndirectRead,
    IndexRead,
    HostRead,
}
