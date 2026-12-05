use bytemuck::{Pod, Zeroable};
use rkyv::{Archive, Deserialize, Serialize};

#[repr(C)]
#[derive(Archive, Serialize, Deserialize, Pod, Zeroable, Debug, PartialEq, Eq, Hash, Clone, Copy)]
pub struct ResourceKey {
    pub value: u64,
}

impl ResourceKey {
    pub const fn new(value: u64) -> Self {
        Self { value }
    }
}

impl From<&ArchivedResourceKey> for ResourceKey {
    fn from(value: &ArchivedResourceKey) -> Self {
        Self::new(value.value.to_native())
    }
}
