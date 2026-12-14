use crate::alpha_mode::AlphaMode;
use crate::resource_key::ResourceKey;
use bytemuck::{Pod, Zeroable};

#[repr(C)]
#[derive(Pod, Zeroable, Clone, Copy, Debug, PartialEq)]
pub struct MaterialLayout {
    pub color_texture: ResourceKey,
    pub normal_texture: ResourceKey,
    pub occlusion_roughness_metallic_texture: ResourceKey,

    pub base_color_factor: [f32; 4],
    pub roughness_factor: f32,
    pub metallic_factor: f32,

    pub alpha_mode: AlphaMode,
    pub alpha_cutoff: f32,
}
