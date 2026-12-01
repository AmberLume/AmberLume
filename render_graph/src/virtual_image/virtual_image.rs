#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct VirtualImage {
    handle: u32,
}

impl VirtualImage {
    pub fn create(id: u32) -> Self {
        Self {
            handle: id
        }
    }
}
