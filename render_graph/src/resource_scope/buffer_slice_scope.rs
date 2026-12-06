use crate::graph::graph_settings::GraphSettings;
use crate::resource_scope::buffer_slice::BufferSlice;
use crate::resource_scope::buffer_slice_allocation::BufferSliceAllocation;
use crate::resource_scope::buffer_slice_source::BufferSliceSource;
use crate::resource_scope::frame_heap::FrameHeap;
use crate::virtual_slice::virtual_slice::VirtualSlice;
use rhi::{Buffer, BufferError, Rhi};
use std::collections::HashMap;
use std::sync::OnceLock;
use utils::{Duplicate, Original};

pub struct BufferSliceScope<R: Rhi> {
    slices: HashMap<VirtualSlice, BufferSlice<R>>,
    heap: Original<FrameHeap<R>>,

    next_slice_id: u32,
}

impl<R: Rhi> BufferSliceScope<R> {
    pub fn create(
        device: &Original<R::Device>,
        frames_in_flight: u32,
        settings: GraphSettings,
    ) -> Result<Self, BufferError> {
        let heap = FrameHeap::create(device, frames_in_flight, settings)?;

        Ok(Self {
            slices: HashMap::new(),
            heap: Original::create(heap),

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

    pub fn get_placeholder(&mut self, label: &'static str) -> VirtualSlice {
        let handle = VirtualSlice::create(self.next_slice_id);

        self.next_slice_id += 1;

        self.slices.insert(
            handle,
            BufferSlice {
                label,
                source: BufferSliceSource::Transient {
                    heap: self.heap.duplicate("buffer slice"),
                },

                allocation: OnceLock::new(),
            },
        );

        handle
    }

    pub fn begin_frame(&mut self, frame_number: u64) {
        self.heap.reset();
        self.heap.set_frame(frame_number);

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

        self.heap.unwrap().destroy();
    }
}
