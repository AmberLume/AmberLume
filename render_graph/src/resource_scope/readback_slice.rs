#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReadbackSlice {
    pub offset: u64,
    pub size: u64,
}
