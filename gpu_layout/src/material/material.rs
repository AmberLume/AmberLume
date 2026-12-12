use bytemuck::{Pod, Zeroable};
use math::Vec4;

#[repr(C, align(16))]
#[derive(Pod, Zeroable, Copy, Clone, Debug)]
pub struct Material {
    pub base_color_factor: Vec4,
    pub roughness_factor: f32,
    pub metallic_factor: f32,

    pub color_texture_index: u32,
    pub normal_texture_index: u32,
    pub occlusion_roughness_metallic_texture_index: u32,

    pub flags: u32,
    pub alpha_cutoff: f32,

    _pad0: u32,
}

impl Material {
    pub const FLAG_ALPHA_OPAQUE: u32 = 1 << 0;
    pub const FLAG_ALPHA_MASK: u32 = 1 << 1;
    pub const FLAG_ALPHA_BLEND: u32 = 1 << 2;

    pub const DEFAULT: Self = Self {
        base_color_factor: Vec4::new(1.0, 0.0, 1.0, 1.0),
        roughness_factor: 1.0,
        metallic_factor: 1.0,

        color_texture_index: 0,
        normal_texture_index: 0,
        occlusion_roughness_metallic_texture_index: 0,

        flags: Self::FLAG_ALPHA_OPAQUE,
        alpha_cutoff: 0.5,

        _pad0: 0,
    };

    pub fn create(
        base_color_factor: Vec4,
        roughness_factor: f32,
        metallic_factor: f32,
        flags: u32,
        alpha_cutoff: f32,
        color_texture_index: u32,
        normal_texture_index: u32,
        occlusion_roughness_metallic_texture_index: u32,
    ) -> Self {
        Self {
            base_color_factor,
            roughness_factor,
            metallic_factor,

            color_texture_index,
            normal_texture_index,
            occlusion_roughness_metallic_texture_index,

            flags,
            alpha_cutoff,

            _pad0: 0,
        }
    }
}
