use asset_codec::BlockFormat;
use resource_data::texture_format::TextureFormat;

pub struct Platform {
    pub name: &'static str,

    pub block_format: BlockFormat,
    pub srgb_format: TextureFormat,
    pub linear_format: TextureFormat,
}

impl Platform {
    pub const DESKTOP: Self = Self {
        name: "desktop",

        block_format: BlockFormat::Bc7,
        srgb_format: TextureFormat::BC7_SRGB,
        linear_format: TextureFormat::BC7_UNORM,
    };

    pub const ANDROID: Self = Self {
        name: "android",

        block_format: BlockFormat::Astc4x4,
        srgb_format: TextureFormat::ASTC_4X4_SRGB,
        linear_format: TextureFormat::ASTC_4X4_UNORM,
    };

    pub const ALL: [Self; 2] = [Self::DESKTOP, Self::ANDROID];
}
