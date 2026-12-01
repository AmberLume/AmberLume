use crate::virtual_image::virtual_image::VirtualImage;
use rhi::Rhi;
use std::collections::HashMap;
use utils::Duplicate;

pub struct ImageResourceScope<R: Rhi> {
    images: HashMap<VirtualImage, Duplicate<R::Image>>,
    next_image_id: u32,
}

impl<R: Rhi> ImageResourceScope<R> {
    pub fn create() -> Self {
        Self {
            images: HashMap::new(),
            next_image_id: 0,
        }
    }

    pub fn get_placeholder(&mut self) -> VirtualImage {
        let handle = VirtualImage::create(self.next_image_id);

        self.next_image_id += 1;

        handle
    }

    pub fn rebind_image(&mut self, handle: VirtualImage, image: Duplicate<R::Image>) {
        self.images.insert(handle, image);
    }

    pub fn get_physical_image(&self, handle: VirtualImage) -> &R::Image {
        self.images.get(&handle).expect("Unknown VirtualImage handle")
    }

    pub fn release_images(&mut self) {
        self.images.clear();
    }
}
