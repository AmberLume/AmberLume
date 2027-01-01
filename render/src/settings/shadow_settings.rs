#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShadowSettings {
    pub cascade_count: u32,
    pub max_distance: f32,

    pub resolution: u32,

    pub split_lambda: f32,
    pub shadow_caster_extension: f32,

    pub z_far_sample_stride: u32,
}
