use crate::resource_scope::image_resource_source::ImageResourceSource;
use rhi::{Rhi, SampledImageIndex, StorageImageIndex};

pub struct ImageResource<R: Rhi> {
    pub(crate) label: &'static str,
    pub(crate) source: ImageResourceSource<R>,

    pub(crate) sampled: Option<SampledImageIndex>,
    pub(crate) storage: Vec<StorageImageIndex>,
}

impl<R: Rhi> ImageResource<R> {
    pub fn image(&self) -> &R::Image {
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

    pub fn sampled(&self) -> SampledImageIndex {
        self.sampled.unwrap_or_else(|| {
            panic!(
                "Image '{}' has no sampled place",
                self.label
            )
        })
    }

    pub fn storage(&self, mip: u32) -> StorageImageIndex {
        *self.storage.get(mip as usize).unwrap_or_else(|| {
            panic!(
                "Image '{}' has no storage place for mip {}",
                self.label, mip
            )
        })
    }
}
