#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct VirtualSlice {
    handle: u32,
}

impl VirtualSlice {
    pub fn create(id: u32) -> Self {
        Self { handle: id }
    }
}
