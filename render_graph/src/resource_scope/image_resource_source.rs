use crate::virtual_image::image_blueprint::ImageBlueprint;
use rhi::Rhi;
use utils::Duplicate;

pub(crate) enum ImageResourceSource<R: Rhi> {
    Imported {
        image: Option<Duplicate<R::Image>>,
    },
    Transient {
        blueprint: ImageBlueprint,
        image: Option<R::Image>,
    },
}
