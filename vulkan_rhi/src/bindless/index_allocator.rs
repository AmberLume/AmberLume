pub(crate) struct IndexAllocator {
    capacity: u32,
    next: u32,
    free: Vec<u32>,
}

impl IndexAllocator {
    pub(crate) fn create(capacity: u32) -> Self {
        Self {
            capacity,
            next: 0,
            free: Vec::new(),
        }
    }

    pub(crate) fn acquire(&mut self) -> Option<u32> {
        if let Some(index) = self.free.pop() {
            return Some(index);
        }

        if self.next == self.capacity {
            return None;
        }

        let index = self.next;

        self.next += 1;

        Some(index)
    }

    pub(crate) fn release(&mut self, index: u32) {
        self.free.push(index);
    }
}
