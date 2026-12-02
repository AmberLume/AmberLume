#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MemoryLocation {
    CpuToGpu,
    GpuOnly,
    GpuToCpu,
}
