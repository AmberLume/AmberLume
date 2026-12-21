use metric_store::{MetricNode, MetricScope};
use rhi::{Buffer, BufferDescription, BufferError, Rhi};
use rollback::rollback;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use utils::Original;

pub(crate) struct FrameHeap<R: Rhi> {
    buffers: Vec<R::Buffer>,

    slot: AtomicUsize,
    top: AtomicU64,
}

impl<R: Rhi> FrameHeap<R> {
    pub(crate) const ALIGNMENT: u64 = 16;

    #[rollback]
    pub(crate) fn create(
        device: &Original<R::Device>,
        frames_in_flight: u32,
        description: BufferDescription,
        label: &str,
    ) -> Result<Self, BufferError> {
        let buffers: Vec<R::Buffer> = (0..frames_in_flight).map(|_| rollback!(
            R::Buffer::create(device, description, label)?,
            |buffer| buffer.destroy(),
        )).collect();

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

    pub(crate) fn write_metrics(&self, metric_scope: &mut MetricScope<'_>) {
        metric_scope.push(MetricNode::Bytes {
            name: "size".into(),
            value: self.buffer().size(),
        });
        metric_scope.push(MetricNode::Bytes {
            name: "used".into(),
            value: self.top.load(Ordering::Relaxed),
        });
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
