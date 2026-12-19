use crate::store::image::backend::image_backend::ImageBackend;
use crate::store::image::backend::image_config::ImageConfig;
use anyhow::Result;
use bytes::Bytes;
use ash::vk::{Extent3D, Format, ImageAspectFlags, ImageCreateFlags, ImageTiling, ImageType, ImageUsageFlags, ImageViewType, SampleCountFlags, SharingMode};
use gpu::ImageDescription;
use gpu::ImageViewDescription;
use resource_data::texture_format::TextureFormat;
use resource_data::texture_layout::TextureLayout;
use resources::ResourceKey;
use resources::ResourceReader;
use resource_residency::ResRef;
use resource_residency::ResourceProvider;
use std::sync::Arc;

pub struct ImageLoader {
    resource_reader: Arc<dyn ResourceReader>,

    image_provider: Arc<ResourceProvider<ImageBackend>>,
}

impl ImageLoader {
    pub fn new(
        resource_reader: Arc<dyn ResourceReader>,
        image_provider: Arc<ResourceProvider<ImageBackend>>,
    ) -> Self {
        Self {
            resource_reader,

            image_provider,
        }
    }

    pub fn load(self: &Arc<Self>, resource_key: ResourceKey) -> Result<Arc<ResRef>> {
        let loader = self.clone();

        self.image_provider.get_or_load(&resource_key, move || loader.read(resource_key))
    }

    fn read(&self, resource_key: ResourceKey) -> Result<ImageConfig> {
        let image_bytes = self.resource_reader.get_resource(resource_key)?;
        let layout = TextureLayout::read(Bytes::from_static(image_bytes));

        let format = match layout.description.format {
            TextureFormat::BC7_UNORM => Format::BC7_UNORM_BLOCK,
            TextureFormat::BC7_SRGB => Format::BC7_SRGB_BLOCK,
            TextureFormat::ASTC_4X4_UNORM => Format::ASTC_4X4_UNORM_BLOCK,
            TextureFormat::ASTC_4X4_SRGB => Format::ASTC_4X4_SRGB_BLOCK,
            TextureFormat { value } => unreachable!("Unknown texture format {}", value),
        };

        let levels = (0..layout.description.mip_count)
            .map(|level| layout.mip(level).to_vec())
            .collect();

        Ok(ImageConfig {
            label: format!("{:016x}", resource_key.value),

            image_description: ImageDescription {
                image_type: ImageType::TYPE_2D,
                format,
                extent: Extent3D {
                    width: layout.description.width,
                    height: layout.description.height,
                    depth: 1,
                },
                mip_levels: layout.description.mip_count,
                array_layers: 1,
                samples: SampleCountFlags::TYPE_1,
                tiling: ImageTiling::OPTIMAL,
                usage: ImageUsageFlags::SAMPLED | ImageUsageFlags::TRANSFER_DST,
                sharing_mode: SharingMode::EXCLUSIVE,
                flags: ImageCreateFlags::empty(),
            },
            image_view_description: ImageViewDescription {
                image_view_type: ImageViewType::TYPE_2D,
                image_aspect_flags: ImageAspectFlags::COLOR,
                base_mip_level: 0,
                level_count: layout.description.mip_count,
                base_array_layer: 0,
                layer_count: 1,
            },

            levels,
        })
    }
}
