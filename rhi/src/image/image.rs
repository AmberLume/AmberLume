use crate::format::format::Format;
use crate::image::image_access::ImageAccess;
use crate::image::image_description::ImageDescription;
use crate::image::image_error::ImageError;
use crate::rhi::Rhi;
use math::Extent2D;
use utils::Duplicate;

pub trait Image<R: Rhi>: Sized + Send + Sync {
    fn create(
        device: &Duplicate<R::Device>,
        description: ImageDescription,
        label: &str,
    ) -> Result<Self, ImageError>;

    fn access(&self, command_buffer: &mut R::CommandBuffer, access: ImageAccess);

    fn access_mip(&self, command_buffer: &mut R::CommandBuffer, mip: u32, access: ImageAccess);

    fn size(&self) -> Extent2D;

    fn format(&self) -> Format;

    fn layers(&self) -> &[R::ImageLayer];

    fn destroy(self);
}
