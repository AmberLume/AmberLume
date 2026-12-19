#[derive(PartialEq, Eq, Hash)]
pub(crate) enum ResourceKey {
    Hash { hash: u64 },
    Index { index: u32 },
}
