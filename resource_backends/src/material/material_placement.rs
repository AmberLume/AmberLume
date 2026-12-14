use stores::Resource;
use utils::Duplicate;

pub(crate) struct MaterialPlacement {
    pub(crate) color_texture: Duplicate<Resource>,
    pub(crate) normal_texture: Duplicate<Resource>,
    pub(crate) occlusion_roughness_metallic_texture: Duplicate<Resource>,
}
