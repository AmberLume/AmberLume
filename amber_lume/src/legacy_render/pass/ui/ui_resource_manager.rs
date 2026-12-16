use gpu::ImageDescription;
use gpu::ImageViewDescription;
use std::collections::HashMap;
use std::sync::Arc;
use ash::vk::{self, Extent3D};
use anyhow::Result;
use math::Extent2D;
use render::{UiImageChange, UiImageId};
use resource_residency::ResRef;
use resource_residency::ResourceProvider;
use resource_store::ImageBackend;
use resource_store::ImageConfig;
use rhi::Format;

pub struct UiResourceManager {
    image_provider: Arc<ResourceProvider<ImageBackend>>,

    texture_map: HashMap<UiImageId, Arc<ResRef>>,
}

impl UiResourceManager {
    pub fn new(image_provider: Arc<ResourceProvider<ImageBackend>>) -> Self {
        Self {
            image_provider,

            texture_map: HashMap::new(),
        }
    }

    pub fn write(&mut self, image_changes: &[UiImageChange]) -> Result<()> {
        for change in image_changes {
            match change {
                UiImageChange::Write { id, size, format, pixels } => {
                    self.add_texture(*id, *size, *format, pixels)?;
                }
                UiImageChange::Remove { id } => {
                    self.texture_map.remove(id);
                }
            }
        }

        Ok(())
    }

    pub fn texture_indices(&self) -> HashMap<UiImageId, u32> {
        self.texture_map
            .iter()
            .map(|(id, image)| (*id, image.id.inner))
            .collect()
    }

    fn add_texture(&mut self, id: UiImageId, size: Extent2D, format: Format, pixels: &[u8]) -> Result<()> {
        let unique_name = format!("yakui_{}", id.index);

        let extent = Extent3D {
            width: size.width,
            height: size.height,
            depth: 1,
        };

        let format = match format {
            Format::R8Unorm => vk::Format::R8_UNORM,
            Format::Rgba8UnormSrgb => vk::Format::R8G8B8A8_UNORM,
            _ => unimplemented!(),
        };

        let image = self.image_provider.reserve()?;

        self.image_provider.write(&image, ImageConfig {
            label: unique_name,

            image_description: ImageDescription::default(
                format,
                extent,
            ),
            image_view_description: ImageViewDescription::default_2d_color(),

            levels: vec![pixels.to_vec()],
        })?;

        self.texture_map.insert(id, image);

        Ok(())
    }

    pub fn destroy(mut self) {
        self.texture_map.clear();
    }
}
