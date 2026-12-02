use crate::virtual_image::image_blueprint::ImageBlueprint;

pub(crate) struct ImageResourceDescription {
    pub label: &'static str,
    pub blueprint: ImageBlueprint,
}
