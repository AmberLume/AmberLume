use crate::resource_scope::image_resource_source::ImageResourceSource;
use math::Extent2D;
use rhi::{Image, ImageAccess, Rhi, SampledImageIndex, StorageImageIndex};

pub struct ImageResource<R: Rhi> {
    pub(crate) label: &'static str,
    pub(crate) source: ImageResourceSource<R>,

    pub(crate) sampled: Option<SampledImageIndex>,
    pub(crate) storage: Vec<Vec<StorageImageIndex>>,
}

impl<R: Rhi> ImageResource<R> {
    fn image(&self) -> &R::Image {
        let image = match &self.source {
            ImageResourceSource::Imported { image } => image.as_deref(),
            ImageResourceSource::Transient { image, .. } => image.as_ref(),
        };

        image.unwrap_or_else(|| {
            panic!(
                "Image '{}' has no physical image in this frame",
                self.label
            )
        })
    }

    pub fn layers(&self) -> &[R::ImageLayer] {
        self.image().layers()
    }

    pub fn size(&self) -> Extent2D {
        self.image().size()
    }

    pub fn access(&self, command_buffer: &mut R::CommandBuffer, access: ImageAccess) {
        self.image().access(command_buffer, access);
    }

    pub fn sampled(&self) -> SampledImageIndex {
        self.sampled.unwrap_or_else(|| {
            panic!(
                "Image '{}' has no sampled place",
                self.label
            )
        })
    }

    pub fn storage(&self, layer: u32, mip: u32) -> StorageImageIndex {
        let place = self
            .storage
            .get(layer as usize)
            .and_then(|mips| mips.get(mip as usize));

        *place.unwrap_or_else(|| {
            panic!(
                "Image '{}' has no storage place for mip {} of layer {}",
                self.label, mip, layer
            )
        })
    }
}
