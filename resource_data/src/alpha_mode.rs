use bytemuck::{Pod, Zeroable};

#[repr(C)]
#[derive(Pod, Zeroable, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct AlphaMode {
    pub value: u32,
}

impl AlphaMode {
    pub const OPAQUE: Self = Self { value: 0 };
    pub const MASK: Self = Self { value: 1 };
    pub const BLEND: Self = Self { value: 2 };
}
