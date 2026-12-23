use crate::resource_scope::buffer_slice::BufferSlice;
use crate::resource_scope::readback_slice::ReadbackSlice;
use crate::virtual_slice::virtual_slice::VirtualSlice;
use rhi::Rhi;
use std::collections::HashMap;
use std::mem::take;

pub struct ReadbackScope {
    frame_slot: usize,
    previous: HashMap<VirtualSlice, ReadbackSlice>,
    current: Vec<HashMap<VirtualSlice, ReadbackSlice>>,
}

impl ReadbackScope {
    pub fn create(frames_in_flight: u32) -> Self {
        Self {
            frame_slot: 0,
            previous: HashMap::new(),
            current: (0..frames_in_flight).map(|_| HashMap::new()).collect(),
        }
    }

    pub fn begin_frame(&mut self, frame_number: u64) {
        self.frame_slot = (frame_number % self.current.len() as u64) as usize;
        self.previous = take(&mut self.current[self.frame_slot]);
    }

    pub fn bind<R: Rhi>(&mut self, handle: VirtualSlice, slice: &BufferSlice<R>) {
        self.current[self.frame_slot].insert(
            handle,
            ReadbackSlice {
                offset: slice.offset(),
                size: slice.size(),
            },
        );
    }

    pub fn get(&self, handle: VirtualSlice) -> Option<ReadbackSlice> {
        self.previous.get(&handle).copied()
    }
}
