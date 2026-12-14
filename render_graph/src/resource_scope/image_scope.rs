use crate::resource_scope::image_resource::ImageResource;
use crate::resource_scope::image_resource_source::ImageResourceSource;
use crate::virtual_image::image_blueprint::ImageBlueprint;
use crate::virtual_image::virtual_image::VirtualImage;
use math::Extent2D;
use rhi::{Image, ImageDescription, ImageError, Rhi};
use std::collections::HashMap;
use utils::Duplicate;

pub struct ImageScope<R: Rhi> {
    device: Duplicate<R::Device>,

    images: HashMap<VirtualImage, ImageResource<R>>,

    next_image_id: u32,
}

impl<R: Rhi> ImageScope<R> {
    pub fn create(device: Duplicate<R::Device>) -> Self {
        Self {
            device,

            images: HashMap::new(),

            next_image_id: 0,
        }
    }

    pub fn get_placeholder(&mut self, label: &'static str) -> VirtualImage {
        let handle = VirtualImage::create(self.next_image_id);

        self.next_image_id += 1;

        self.images.insert(
            handle,
            ImageResource {
                label,
                source: ImageResourceSource::Imported { image: None },
            },
        );

        handle
    }

    pub fn create_from_description(
        &mut self,
        label: &'static str,
        blueprint: ImageBlueprint,
    ) -> VirtualImage {
        let handle = VirtualImage::create(self.next_image_id);

        self.next_image_id += 1;

        self.images.insert(
            handle,
            ImageResource {
                label,
                source: ImageResourceSource::Transient {
                    blueprint,
                    image: None,
                },
            },
        );

        handle
    }

    pub fn bind(&mut self, handle: VirtualImage, image: Duplicate<R::Image>) {
        let resource = self
            .images
            .get_mut(&handle)
            .expect("Unknown VirtualImage handle");

        let ImageResourceSource::Imported { image: bound } = &mut resource.source else {
            panic!(
                "Image '{}' is transient, it cannot be bound",
                resource.label
            );
        };

        *bound = Some(image);
    }

    pub fn set_target_size(&mut self, size: Extent2D) -> Result<(), ImageError> {
        for resource in self.images.values_mut() {
            let ImageResourceSource::Transient { blueprint, image } = &mut resource.source else {
                continue;
            };

            let extent = blueprint.size.resolve(size);

            if let Some(image) = image
                && image.size() == extent
            {
                continue;
            }

            if let Some(image) = image.take() {
                image.destroy();
            }

            let description = ImageDescription {
                format: blueprint.format,
                extent,
                usage: blueprint.usage,
                mip_levels: blueprint.mip_levels,
                array_layers: blueprint.array_layers,
            };

            *image = Some(R::Image::create(&self.device, description, resource.label)?);
        }

        Ok(())
    }

    pub fn get_physical(&self, handle: VirtualImage) -> &R::Image {
        let resource = self
            .images
            .get(&handle)
            .expect("Unknown VirtualImage handle");

        let image = match &resource.source {
            ImageResourceSource::Imported { image } => image.as_deref(),
            ImageResourceSource::Transient { image, .. } => image.as_ref(),
        };

        image.unwrap_or_else(|| {
            panic!(
                "Image '{}' has no physical image in this frame",
                resource.label
            )
        })
    }

    pub fn release(&mut self) {
        for resource in self.images.values_mut() {
            if let ImageResourceSource::Imported { image } = &mut resource.source {
                *image = None;
            }
        }
    }

    pub(crate) fn destroy(self) {
        for resource in self.images.into_values() {
            if let ImageResourceSource::Transient {
                image: Some(image), ..
            } = resource.source
            {
                image.destroy();
            }
        }
    }
}
