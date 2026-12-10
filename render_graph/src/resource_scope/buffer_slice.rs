use crate::resource_scope::buffer_slice_allocation::BufferSliceAllocation;
use crate::resource_scope::buffer_slice_source::BufferSliceSource;
use rhi::{Buffer, Rhi};
use std::mem::size_of_val;
use std::sync::OnceLock;

pub struct BufferSlice<R: Rhi> {
    pub(crate) label: &'static str,
    pub(crate) source: BufferSliceSource<R>,

    pub(crate) allocation: OnceLock<BufferSliceAllocation>,
}

impl<R: Rhi> BufferSlice<R> {
    pub fn buffer(&self) -> &R::Buffer {
        match &self.source {
            BufferSliceSource::Imported { buffer } => buffer,
            BufferSliceSource::Transient { heap } => heap.buffer(),
        }
    }

    pub fn write<T: Copy>(&self, data: &[T]) {
        let BufferSliceSource::Transient { heap } = &self.source else {
            panic!("Slice '{}' is imported, it cannot be written", self.label);
        };

        let size = size_of_val(data) as u64;
        let offset = heap.allocate(size);

        if self
            .allocation
            .set(BufferSliceAllocation { offset, size })
            .is_err()
        {
            panic!("Slice '{}' is written twice in one frame", self.label);
        }

        heap.buffer().write(offset, data);
    }

    pub fn reserve(&self, size: u64) {
        let BufferSliceSource::Transient { heap } = &self.source else {
            panic!("Slice '{}' is imported, it cannot be reserved", self.label);
        };

        let offset = heap.allocate(size);

        if self
            .allocation
            .set(BufferSliceAllocation { offset, size })
            .is_err()
        {
            panic!("Slice '{}' is reserved twice in one frame", self.label);
        }
    }

    pub fn offset(&self) -> u64 {
        self.allocation().offset
    }

    pub fn size(&self) -> u64 {
        self.allocation().size
    }

    fn allocation(&self) -> BufferSliceAllocation {
        *self.allocation.get().unwrap_or_else(|| {
            panic!(
                "Slice '{}' is read without a write in this frame",
                self.label
            )
        })
    }
}
