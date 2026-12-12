use gpu_layout::SkeletonBone;

#[derive(Clone)]
pub struct SkeletonConfig {
    pub name: String,

    pub bones: Vec<SkeletonBone>,
}
