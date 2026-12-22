use crate::graph::graph_settings::GraphSettings;
use crate::resource_scope::buffer_slice::BufferSlice;
use crate::resource_scope::buffer_slice_allocation::BufferSliceAllocation;
use crate::resource_scope::buffer_slice_source::BufferSliceSource;
use crate::resource_scope::frame_heap::FrameHeap;
use crate::virtual_slice::virtual_slice::VirtualSlice;
use rhi::{Buffer, BufferDescription, BufferError, BufferUsage, MemoryLocation, Rhi};
use rollback::rollback;
use std::collections::HashMap;
use std::sync::OnceLock;
use utils::{Duplicate, Original};

pub struct BufferSliceScope<R: Rhi> {
    slices: HashMap<VirtualSlice, BufferSlice<R>>,
    pub(crate) cpu_to_gpu_heap: Original<FrameHeap<R>>,
    pub(crate) gpu_only_heap: Original<FrameHeap<R>>,
    pub(crate) gpu_to_cpu_heap: Original<FrameHeap<R>>,

    next_slice_id: u32,
}

impl<R: Rhi> BufferSliceScope<R> {
    #[rollback]
    pub fn create(
        device: &Original<R::Device>,
        frames_in_flight: u32,
        settings: GraphSettings,
    ) -> Result<Self, BufferError> {
        let cpu_to_gpu_heap = rollback!(
            FrameHeap::create(
                device,
                frames_in_flight,
                BufferDescription {
                    size: settings.initial_cpu_to_gpu_heap_size,
                    usage: BufferUsage {
                        storage: true,
                        index: false,
                        indirect: false,
                        copy_source: false,
                        copy_destination: false,
                    },
                    location: MemoryLocation::CpuToGpu,
                },
                "cpu to gpu heap",
            )?,
            cpu_to_gpu_heap.destroy()
        );

        let gpu_only_heap = rollback!(
            FrameHeap::create(
                device,
                frames_in_flight,
                BufferDescription {
                    size: settings.initial_gpu_only_heap_size,
                    usage: BufferUsage {
                        storage: true,
                        index: false,
                        indirect: true,
                        copy_source: false,
                        copy_destination: true,
                    },
                    location: MemoryLocation::GpuOnly,
                },
                "gpu only heap",
            )?,
            gpu_only_heap.destroy()
        );

        let gpu_to_cpu_heap = rollback!(
            FrameHeap::create(
                device,
                frames_in_flight,
                BufferDescription {
                    size: settings.initial_gpu_to_cpu_heap_size,
                    usage: BufferUsage {
                        storage: true,
                        index: false,
                        indirect: false,
                        copy_source: false,
                        copy_destination: true,
                    },
                    location: MemoryLocation::GpuToCpu,
                },
                "gpu to cpu heap",
            )?,
            gpu_to_cpu_heap.destroy()
        );

        Ok(Self {
            slices: HashMap::new(),
            cpu_to_gpu_heap: Original::create(cpu_to_gpu_heap),
            gpu_only_heap: Original::create(gpu_only_heap),
            gpu_to_cpu_heap: Original::create(gpu_to_cpu_heap),

            next_slice_id: 0,
        })
    }

    pub fn import(&mut self, label: &'static str, buffer: Duplicate<R::Buffer>) -> VirtualSlice {
        let handle = VirtualSlice::create(self.next_slice_id);

        self.next_slice_id += 1;

        let allocation = BufferSliceAllocation {
            offset: 0,
            size: buffer.size(),
        };

        self.slices.insert(
            handle,
            BufferSlice {
                label,
                source: BufferSliceSource::Imported { buffer },

                allocation: OnceLock::from(allocation),
            },
        );

        handle
    }

    pub fn get_cpu_to_gpu_placeholder(&mut self, label: &'static str) -> VirtualSlice {
        let handle = VirtualSlice::create(self.next_slice_id);

        self.next_slice_id += 1;

        self.slices.insert(
            handle,
            BufferSlice {
                label,
                source: BufferSliceSource::Transient {
                    heap: self.cpu_to_gpu_heap.duplicate("buffer slice"),
                },

                allocation: OnceLock::new(),
            },
        );

        handle
    }

    pub fn get_gpu_only_placeholder(&mut self, label: &'static str) -> VirtualSlice {
        let handle = VirtualSlice::create(self.next_slice_id);

        self.next_slice_id += 1;

        self.slices.insert(
            handle,
            BufferSlice {
                label,
                source: BufferSliceSource::Transient {
                    heap: self.gpu_only_heap.duplicate("buffer slice"),
                },

                allocation: OnceLock::new(),
            },
        );

        handle
    }

    pub fn get_gpu_to_cpu_placeholder(&mut self, label: &'static str) -> VirtualSlice {
        let handle = VirtualSlice::create(self.next_slice_id);

        self.next_slice_id += 1;

        self.slices.insert(
            handle,
            BufferSlice {
                label,
                source: BufferSliceSource::Transient {
                    heap: self.gpu_to_cpu_heap.duplicate("buffer slice"),
                },

                allocation: OnceLock::new(),
            },
        );

        handle
    }

    pub fn begin_frame(&mut self, frame_number: u64) {
        self.cpu_to_gpu_heap.reset();
        self.cpu_to_gpu_heap.set_frame(frame_number);
        self.gpu_only_heap.reset();
        self.gpu_only_heap.set_frame(frame_number);
        self.gpu_to_cpu_heap.reset();
        self.gpu_to_cpu_heap.set_frame(frame_number);

        self.slices
            .values_mut()
            .filter(|slice| matches!(slice.source, BufferSliceSource::Transient { .. }))
            .for_each(|slice| slice.allocation = OnceLock::new());
    }

    pub fn get_physical(&self, handle: VirtualSlice) -> &BufferSlice<R> {
        self.slices
            .get(&handle)
            .expect("Unknown VirtualSlice handle")
    }

    pub(crate) fn destroy(self) {
        drop(self.slices);

        self.cpu_to_gpu_heap.unwrap().destroy();
        self.gpu_only_heap.unwrap().destroy();
        self.gpu_to_cpu_heap.unwrap().destroy();
    }
}
