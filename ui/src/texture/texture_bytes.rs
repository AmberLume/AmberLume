use bytes::Bytes;
use resource_data::texture_format::TextureFormat;
use resource_data::texture_layout::TextureLayout;
use yakui::paint::Texture;

pub(crate) fn texture_bytes(texture: &Texture) -> Bytes {
    let size = texture.size();

    let format = match texture.format() {
        yakui::paint::TextureFormat::R8 => TextureFormat::R8_UNORM,
        yakui::paint::TextureFormat::Rgba8Srgb => TextureFormat::RGBA8_SRGB,
        format => unimplemented!("Unsupported texture format {:?}", format),
    };

    TextureLayout::pack(size.x, size.y, format, &[texture.data()]).to_bytes()
}
