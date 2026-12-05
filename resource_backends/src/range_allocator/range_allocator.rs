use crate::range_allocator::allocation::Allocation;
use crate::range_allocator::range_allocator_error::RangeAllocatorError;
use parking_lot::Mutex;
use std::collections::BTreeMap;

pub struct RangeAllocator {
    free: Mutex<BTreeMap<u32, u32>>,
}

impl RangeAllocator {
    pub fn create(base: u32, capacity: u32) -> Self {
        Self {
            free: Mutex::new(BTreeMap::from([(base, capacity)])),
        }
    }

    pub fn allocate(&self, size: u32) -> Result<Allocation, RangeAllocatorError> {
        if size == 0 {
            return Err(RangeAllocatorError::ZeroSize);
        }

        let mut free = self.free.lock();

        let (offset, free_size) = free
            .iter()
            .find(|(_, free_size)| **free_size >= size)
            .map(|(offset, free_size)| (*offset, *free_size))
            .ok_or(RangeAllocatorError::OutOfSpace)?;

        free.remove(&offset);

        if free_size > size {
            free.insert(offset + size, free_size - size);
        }

        Ok(Allocation { offset, size })
    }

    pub fn release(&self, allocation: Allocation) {
        let mut free = self.free.lock();

        let mut offset = allocation.offset;
        let mut size = allocation.size;

        if let Some(right_size) = free.remove(&(offset + size)) {
            size += right_size;
        }

        if let Some((&left_offset, &left_size)) = free.range(..offset).next_back()
            && left_offset + left_size == offset
        {
            free.remove(&left_offset);

            offset = left_offset;
            size += left_size;
        }

        free.insert(offset, size);
    }
}
