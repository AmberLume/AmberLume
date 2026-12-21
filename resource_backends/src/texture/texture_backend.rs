use anyhow::Result;
use bytes::Bytes;
use dashmap::DashMap;
use gpu_stores::ResourceBackend;
use logger::info;
use math::Extent2D;
use metric_store::MetricScope;
use resource_data::texture_format::TextureFormat;
use resource_data::texture_layout::TextureLayout;
use rhi::{Bindless, DirectStorage, Format, Image, ImageDescription, ImageUsage, Rhi, SampledImageIndex};
use rollback::rollback;
use stores::ResourceId;
use utils::{Duplicate, Original};

pub struct TextureBackend<R: Rhi> {
    device: Duplicate<R::Device>,
    direct_storage: Duplicate<R::DirectStorage>,
    bindless: Duplicate<R::Bindless>,

    images: DashMap<ResourceId, Original<R::Image>>,
}

impl<R: Rhi> TextureBackend<R> {
    pub fn create(
        device: Duplicate<R::Device>,
        direct_storage: Duplicate<R::DirectStorage>,
        bindless: Duplicate<R::Bindless>,
    ) -> Self {
        Self {
            device,
            direct_storage,
            bindless,

            images: DashMap::new(),
        }
    }
}

impl<R: Rhi> ResourceBackend for TextureBackend<R> {
    #[rollback]
    fn write(&self, id: ResourceId, bytes: Bytes) -> Result<()> {
        let layout = TextureLayout::read(bytes);

        let format = match layout.description.format {
            TextureFormat::BC7_UNORM => Format::Bc7Unorm,
            TextureFormat::BC7_SRGB => Format::Bc7Srgb,
            TextureFormat::ASTC_4X4_UNORM => Format::Astc4x4Unorm,
            TextureFormat::ASTC_4X4_SRGB => Format::Astc4x4Srgb,
            TextureFormat::R8_UNORM => Format::R8Unorm,
            TextureFormat::RGBA8_SRGB => Format::Rgba8UnormSrgb,
            TextureFormat { value } => unreachable!("Unknown texture format {}", value),
        };

        let description = ImageDescription {
            format,
            extent: Extent2D {
                width: layout.description.width,
                height: layout.description.height,
            },
            usage: ImageUsage {
                color_attachment: false,
                depth_attachment: false,
                copy_destination: false,
                upload: true,
                sampled: true,
                storage: false,
            },
            mip_levels: layout.description.mip_count,
            array_layers: 1,
        };

        let image = rollback!(
            Original::create(R::Image::create(&self.device, description, &format!("texture {}", id.index))?),
            image.unwrap().destroy()
        );

        let tokens = (0..layout.description.mip_count)
            .map(|mip_level| self.direct_storage.write_image(layout.mip(mip_level), &image, mip_level))
            .collect::<Vec<_>>();

        for token in tokens {
            self.direct_storage.wait(token)?;
        }

        self.bindless.bind_sampled(&image, SampledImageIndex { index: id.index });

        info!(
            "Uploaded texture: index: {}, {}x{}, {} mips, {:?}",
            id.index, layout.description.width, layout.description.height, layout.description.mip_count, format
        );

        self.images.insert(id, image);

        Ok(())
    }

    fn erase(&self, id: ResourceId) {
        if let Some((_, image)) = self.images.remove(&id) {
            image.unwrap().destroy();

            info!("Destroyed texture: index: {}", id.index);
        }
    }

    fn write_metrics(&self, _metric_scope: &mut MetricScope<'_>) {}

    fn destroy(self) {
        for (_, image) in self.images {
            image.unwrap().destroy();
        }
    }
}
