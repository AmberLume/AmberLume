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
    pub const R8_UNORM: Self = Self { value: 4 };
    pub const RGBA8_SRGB: Self = Self { value: 5 };

    pub fn size(self, width: u32, height: u32) -> usize {
        let width = width as usize;
        let height = height as usize;

        match self {
            Self::BC7_UNORM | Self::BC7_SRGB | Self::ASTC_4X4_UNORM | Self::ASTC_4X4_SRGB => {
                width.div_ceil(4) * height.div_ceil(4) * 16
            }
            Self::R8_UNORM => width * height,
            Self::RGBA8_SRGB => width * height * 4,
            Self { value } => unreachable!("Unknown texture format {}", value),
        }
    }
}
