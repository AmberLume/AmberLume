use math::Vec4;
use crate::store::image::loaders::image_loader::ImageLoader;
use crate::store::material::backend::material_backend::MaterialBackend;
use crate::store::material::backend::material_config::MaterialConfig;
use anyhow::Result;
use bytemuck::from_bytes;
use resource_data::material_layout::MaterialLayout;
use resources::ResourceKey;
use resources::ResourceReader;
use resource_residency::ResRef;
use resource_residency::ResourceProvider;
use std::sync::Arc;

pub struct MaterialLoader {
    resource_reader: Arc<dyn ResourceReader>,

    material_provider: Arc<ResourceProvider<MaterialBackend>>,

    image_loader: Arc<ImageLoader>,
}

impl MaterialLoader {
    pub fn new(
        resource_reader: Arc<dyn ResourceReader>,
        material_provider: Arc<ResourceProvider<MaterialBackend>>,
        image_loader: Arc<ImageLoader>,
    ) -> Self {
        Self {
            resource_reader,

            material_provider,

            image_loader,
        }
    }

    pub fn load(self: &Arc<Self>, resource_key: ResourceKey) -> Result<Arc<ResRef>> {
        let loader = self.clone();

        self.material_provider.get_or_load(&resource_key, move || loader.read(resource_key))
    }

    fn read(&self, resource_key: ResourceKey) -> Result<MaterialConfig> {
        let material_bytes = self.resource_reader.get_resource(resource_key)?;
        let layout = from_bytes::<MaterialLayout>(&material_bytes[..size_of::<MaterialLayout>()]);

        let color_image = self.image_loader.load(layout.color_texture)?;
        let normal_image = self.image_loader.load(layout.normal_texture)?;
        let orm_image = self.image_loader.load(layout.occlusion_roughness_metallic_texture)?;

        Ok(MaterialConfig {
            base_color_factor: Vec4::from_array(layout.base_color_factor),
            roughness_factor: layout.roughness_factor,
            metallic_factor: layout.metallic_factor,

            alpha_mode: layout.alpha_mode,
            alpha_cutoff: layout.alpha_cutoff,

            color_image,
            normal_image,
            orm_image,
        })
    }
}
