use crate::graph::image_counts::ImageCounts;
use crate::resource_scope::image_resource::ImageResource;
use crate::resource_scope::image_resource_source::ImageResourceSource;
use crate::virtual_image::image_blueprint::ImageBlueprint;
use crate::virtual_image::virtual_image::VirtualImage;
use math::Extent2D;
use rhi::{Bindless, Image, ImageDescription, ImageError, ImageLayer, Rhi, SampledImageIndex, StorageImageIndex};
use std::collections::HashMap;
use utils::Duplicate;

pub struct ImageScope<R: Rhi> {
    device: Duplicate<R::Device>,
    bindless: Duplicate<R::Bindless>,

    images: HashMap<VirtualImage, ImageResource<R>>,

    next_image_id: u32,

    next_sampled_index: u32,
    sampled_end: u32,

    next_storage_index: u32,
    storage_end: u32,
}

impl<R: Rhi> ImageScope<R> {
    pub fn create(device: Duplicate<R::Device>, bindless: Duplicate<R::Bindless>, images: ImageCounts) -> Self {
        Self {
            device,
            bindless,

            images: HashMap::new(),

            next_image_id: 0,

            next_sampled_index: images.textures,
            sampled_end: images.textures + images.sampled,

            next_storage_index: 0,
            storage_end: images.storage,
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

                sampled: None,
                storage: Vec::new(),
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

        let sampled = if blueprint.usage.sampled {
            if self.next_sampled_index == self.sampled_end {
                panic!("Image scope is out of sampled places: '{}'", label);
            }

            let index = SampledImageIndex {
                index: self.next_sampled_index,
            };

            self.next_sampled_index += 1;

            Some(index)
        } else {
            None
        };

        let storage = if blueprint.usage.storage {
            let first = self.next_storage_index;

            self.next_storage_index += blueprint.array_layers * blueprint.mip_levels;

            if self.next_storage_index > self.storage_end {
                panic!("Image scope is out of storage places: '{}'", label);
            }

            (first..self.next_storage_index)
                .map(|index| StorageImageIndex { index })
                .collect::<Vec<_>>()
                .chunks(blueprint.mip_levels as usize)
                .map(|places| places.to_vec())
                .collect()
        } else {
            Vec::new()
        };

        self.images.insert(
            handle,
            ImageResource {
                label,
                source: ImageResourceSource::Transient {
                    blueprint,
                    image: None,
                },

                sampled,
                storage,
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

            let created = R::Image::create(&self.device, description, resource.label)?;

            if let Some(index) = resource.sampled {
                self.bindless.bind_sampled(&created, index);
            }

            for (layer, places) in created.layers().iter().zip(&resource.storage) {
                for (mip, index) in layer.mips().iter().zip(places) {
                    self.bindless.bind_storage(mip, *index);
                }
            }

            *image = Some(created);
        }

        Ok(())
    }

    pub fn get_physical(&self, handle: VirtualImage) -> &ImageResource<R> {
        self.images
            .get(&handle)
            .expect("Unknown VirtualImage handle")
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
