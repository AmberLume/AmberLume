use crate::resource_scope::image_resource_description::ImageResourceDescription;
use crate::resource_scope::image_resource_entry::ImageResourceEntry;
use crate::virtual_image::image_blueprint::ImageBlueprint;
use crate::virtual_image::virtual_image::VirtualImage;
use math::Extent2D;
use rhi::{Image, ImageDescription, ImageError, Rhi};
use std::collections::HashMap;
use utils::{Duplicate, Original};

pub struct ImageResourceScope<R: Rhi> {
    images: HashMap<VirtualImage, ImageResourceEntry<R>>,
    descriptions: HashMap<VirtualImage, ImageResourceDescription>,

    next_image_id: u32,
}

impl<R: Rhi> ImageResourceScope<R> {
    pub fn create() -> Self {
        Self {
            images: HashMap::new(),
            descriptions: HashMap::new(),

            next_image_id: 0,
        }
    }

    pub fn get_placeholder(&mut self) -> VirtualImage {
        let handle = VirtualImage::create(self.next_image_id);

        self.next_image_id += 1;

        handle
    }

    pub fn create_from_description(
        &mut self,
        label: &'static str,
        blueprint: ImageBlueprint,
    ) -> VirtualImage {
        let handle = VirtualImage::create(self.next_image_id);

        self.next_image_id += 1;

        self.descriptions
            .insert(handle, ImageResourceDescription { label, blueprint });

        handle
    }

    pub fn rebind_image(&mut self, handle: VirtualImage, image: Duplicate<R::Image>) {
        self.images
            .insert(handle, ImageResourceEntry::Imported { image });
    }

    pub fn set_target_size(
        &mut self,
        device: &Original<R::Device>,
        size: Extent2D,
    ) -> Result<(), ImageError> {
        for (handle, description) in &self.descriptions {
            let extent = description.blueprint.size.resolve(size);

            if let Some(ImageResourceEntry::Transient { image }) = self.images.get(handle)
                && image.size() == extent
            {
                continue;
            }

            if let Some(ImageResourceEntry::Transient { image }) = self.images.remove(handle) {
                image.destroy();
            }

            let image_description = ImageDescription {
                format: description.blueprint.format,
                extent,
                usage: description.blueprint.usage,
                mip_levels: description.blueprint.mip_levels,
                array_layers: description.blueprint.array_layers,
            };

            let image = R::Image::create(device, image_description, description.label)?;

            self.images
                .insert(*handle, ImageResourceEntry::Transient { image });
        }

        Ok(())
    }

    pub fn get_physical_image(&self, handle: VirtualImage) -> &R::Image {
        match self
            .images
            .get(&handle)
            .expect("Unknown VirtualImage handle")
        {
            ImageResourceEntry::Transient { image } => image,
            ImageResourceEntry::Imported { image } => image,
        }
    }

    pub fn release_images(&mut self) {
        self.images
            .retain(|_, entry| matches!(entry, ImageResourceEntry::Transient { .. }));
    }

    pub(crate) fn destroy(self) {
        for entry in self.images.into_values() {
            if let ImageResourceEntry::Transient { image } = entry {
                image.destroy();
            }
        }
    }
}
