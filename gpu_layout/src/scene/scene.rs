use bytemuck::{Pod, Zeroable};
use math::Vec3;

#[repr(C)]
#[derive(Pod, Zeroable, Copy, Clone, Debug)]
pub struct Scene {
    pub light_direction: Vec3,
    pub light_intensity: f32,

    pub light_color: Vec3,
    pub time: f32,
}

impl Scene {
    pub fn create(light_direction: Vec3, light_color: Vec3, light_intensity: f32, time: f32) -> Self {
        Self {
            light_direction,
            light_intensity,

            light_color,
            time,
        }
    }
}
