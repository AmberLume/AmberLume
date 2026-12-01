use ash::vk::{ImageAspectFlags, ImageViewType};

pub(crate) struct ImageViewDescription {
    pub view_type: ImageViewType,
    pub aspect: ImageAspectFlags,
}
