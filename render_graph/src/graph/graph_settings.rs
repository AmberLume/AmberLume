#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GraphSettings {
    pub initial_cpu_to_gpu_heap_size: u64,
    pub initial_gpu_only_heap_size: u64,
    pub initial_gpu_to_cpu_heap_size: u64,
}
