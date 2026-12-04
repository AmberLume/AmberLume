use crate::resource::resource_id::ResourceId;
use crate::store::store_error::StoreError;

pub(crate) struct Indices {
    next: u32,
    end: u32,

    free: Vec<ResourceId>,
}

impl Indices {
    pub(crate) fn create(base: u32, capacity: u32) -> Self {
        Self {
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
}
