#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ResourceId {
    pub index: u32,
    pub generation: u32,
}
