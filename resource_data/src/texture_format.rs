use bytemuck::{Pod, Zeroable};

#[repr(C)]
#[derive(Pod, Zeroable, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TextureFormat {
    pub value: u32,
}

impl TextureFormat {
    pub const BC7_UNORM: Self = Self { value: 0 };
    pub const BC7_SRGB: Self = Self { value: 1 };
    pub const ASTC_4X4_UNORM: Self = Self { value: 2 };
    pub const ASTC_4X4_SRGB: Self = Self { value: 3 };
}
