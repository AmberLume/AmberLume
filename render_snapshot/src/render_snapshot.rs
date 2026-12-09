use crate::camera_view::CameraView;
use crate::animation_pose::AnimationPose;
use crate::debug_line::DebugLine;
use math::{Mat4, Vec3, Vec4};

#[derive(Copy, Clone, PartialEq, Eq, Hash, Debug)]
pub struct RenderEntityId(pub u64);

impl RenderEntityId {
    pub const STATIC: Self = Self(0);
}

pub struct RenderSnapshot {
    pub camera: CameraView,

    pub global_shadows_direction: Vec3,
    pub global_shadows_color: Vec3,
    pub global_shadows_intensity: f32,
    pub global_ibl_intensity: f32,

    pub time: f32,

    pub entities: Vec<RenderEntity>,

    pub debug_lines: Vec<DebugLine>,
}

pub struct RenderEntity {
    pub id: RenderEntityId,

    pub transform_matrix: Mat4,

    pub legacy_mesh_id: u32,
    pub mesh_id: u32,
    pub animation: Option<EntityAnimation>,
    pub outline: Vec4,
}

pub struct EntityAnimation {
    pub skeleton_id: u32,

    pub pose: AnimationPose,

    pub skin_id: u32,
}
