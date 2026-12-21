use crate::resource::resource_id::ResourceId;
use crate::store::store_error::StoreError;

pub(crate) struct Indices {
    base: u32,
    next: u32,
    end: u32,

    free: Vec<ResourceId>,
}

impl Indices {
    pub(crate) fn create(base: u32, capacity: u32) -> Self {
        Self {
            base,
            next: base,
            end: base + capacity,

            free: Vec::new(),
        }
    }

    pub(crate) fn acquire(&mut self) -> Result<ResourceId, StoreError> {
        if let Some(id) = self.free.pop() {
            return Ok(id);
        }

        if self.next == self.end {
            return Err(StoreError::OutOfIndices);
        }

        let id = ResourceId {
            index: self.next,
            generation: 0,
        };

        self.next += 1;

        Ok(id)
    }

    pub(crate) fn release(&mut self, id: ResourceId) {
        self.free.push(ResourceId {
            index: id.index,
            generation: id.generation + 1,
        });
    }

    pub(crate) fn used(&self) -> u32 {
        self.next - self.base - self.free.len() as u32
    }

    pub(crate) fn capacity(&self) -> u32 {
        self.end - self.base
    }
}
