use crate::state_machine::play_mode::PlayMode;
use resources::AnimationResource;

pub struct AnimationStateBlueprint {
    pub clip: AnimationResource,
    pub speed: f32,
    pub mode: PlayMode,
}
