#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShadowSettings {
    pub cascade_count: u32,
    pub max_distance: f32,

    pub resolution: u32,

    pub bias: f32,
    pub normal_bias: f32,
    pub pcf_sample_count: u32,
    pub pcf_world_radius: f32,
    pub cascade_blend_range: f32,

    pub split_lambda: f32,
    pub shadow_caster_extension: f32,

    pub z_far_sample_stride: u32,
}
