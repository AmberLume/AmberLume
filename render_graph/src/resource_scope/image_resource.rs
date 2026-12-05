use crate::resource_scope::image_resource_source::ImageResourceSource;
use rhi::Rhi;

pub(crate) struct ImageResource<R: Rhi> {
    pub label: &'static str,
    pub source: ImageResourceSource<R>,
}
