use gltf::material::AlphaMode as GltfAlphaMode;
use resource_data::alpha_mode::AlphaMode;

pub fn alpha_mode(gltf_alpha_mode: GltfAlphaMode) -> AlphaMode {
    match gltf_alpha_mode {
        GltfAlphaMode::Opaque => AlphaMode::OPAQUE,
        GltfAlphaMode::Mask => AlphaMode::MASK,
        GltfAlphaMode::Blend => AlphaMode::BLEND,
    }
}
