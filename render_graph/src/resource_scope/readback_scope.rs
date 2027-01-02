use crate::resource_scope::buffer_slice::BufferSlice;
use crate::resource_scope::buffer_slice_allocation::BufferSliceAllocation;
use crate::resource_scope::frame_heap::FrameHeap;
use crate::virtual_slice::virtual_slice::VirtualSlice;
use bytemuck::{pod_read_unaligned, Pod};
use rhi::{Buffer, Rhi};
use std::collections::HashMap;
use utils::Duplicate;

pub struct ReadbackScope<R: Rhi> {
    heap: Duplicate<FrameHeap<R>>,

    frame_slot: usize,
    allocations: Vec<HashMap<VirtualSlice, BufferSliceAllocation>>,
}

impl<R: Rhi> ReadbackScope<R> {
    pub fn create(frames_in_flight: u32, heap: Duplicate<FrameHeap<R>>) -> Self {
        Self {
            heap,

            frame_slot: 0,
            allocations: (0..frames_in_flight).map(|_| HashMap::new()).collect(),
        }
    }

    pub fn begin_frame(&mut self, frame_number: u64) {
        self.frame_slot = (frame_number % self.allocations.len() as u64) as usize;
    }

    pub fn bind(&mut self, handle: VirtualSlice, slice: &BufferSlice<R>) {
        self.allocations[self.frame_slot].insert(
            handle,
            BufferSliceAllocation {
                offset: slice.offset(),
                size: slice.size(),
            },
        );
    }

    pub fn get<T: Pod>(&self, handle: VirtualSlice) -> Option<T> {
        let slice = self.allocations[self.frame_slot].get(&handle)?;
        let bytes = self.heap.buffer().read(slice.offset, slice.size);

        Some(pod_read_unaligned(bytes))
    }

    pub fn get_array<T: Pod>(&self, handle: VirtualSlice) -> Option<Vec<T>> {
        let slice = self.allocations[self.frame_slot].get(&handle)?;
        let bytes = self.heap.buffer().read(slice.offset, slice.size);

        Some(bytes.chunks_exact(size_of::<T>()).map(pod_read_unaligned).collect())
    }

    pub fn destroy(self) {}
}
