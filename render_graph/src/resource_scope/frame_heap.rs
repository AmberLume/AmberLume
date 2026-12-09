use crate::graph::graph_settings::GraphSettings;
use rhi::{Buffer, BufferDescription, BufferError, BufferUsage, MemoryLocation, Rhi};
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use utils::Original;

pub(crate) struct FrameHeap<R: Rhi> {
    buffers: Vec<R::Buffer>,

    slot: AtomicUsize,
    top: AtomicU64,
}

impl<R: Rhi> FrameHeap<R> {
    pub(crate) const ALIGNMENT: u64 = 16;

    pub(crate) fn create(
        device: &Original<R::Device>,
        frames_in_flight: u32,
        settings: GraphSettings,
    ) -> Result<Self, BufferError> {
        let description = BufferDescription {
            size: settings.initial_frame_heap_size,
            usage: BufferUsage {
                storage: true,
                index: false,
                indirect: false,
                copy_source: false,
                copy_destination: false,
            },
            location: MemoryLocation::CpuToGpu,
        };

        let mut buffers = Vec::with_capacity(frames_in_flight as usize);

        for _ in 0..frames_in_flight {
            match R::Buffer::create(device, description, "frame heap") {
                Ok(buffer) => buffers.push(buffer),
                Err(error) => {
                    for buffer in buffers {
                        buffer.destroy();
                    }

                    return Err(error);
                }
            }
        }

        Ok(Self {
            buffers,

            slot: AtomicUsize::new(0),
            top: AtomicU64::new(0),
        })
    }

    pub(crate) fn reset(&self) {
        self.top.store(0, Ordering::Relaxed);
    }

    pub(crate) fn set_frame(&self, frame_number: u64) {
        self.slot.store((frame_number % self.buffers.len() as u64) as usize, Ordering::Relaxed);
    }

    pub(crate) fn allocate(&self, size: u64) -> u64 {
        let step = size.max(Self::ALIGNMENT).next_multiple_of(Self::ALIGNMENT);
        let offset = self.top.fetch_add(step, Ordering::Relaxed);
        let capacity = self.buffer().size();

        if offset + size > capacity {
            panic!(
                "Frame heap is full: {} bytes at {} of {}",
                size, offset, capacity
            );
        }

        offset
    }

    pub(crate) fn buffer(&self) -> &R::Buffer {
        &self.buffers[self.slot.load(Ordering::Relaxed)]
    }

    pub(crate) fn destroy(self) {
        for buffer in self.buffers {
            buffer.destroy();
        }
    }
}
