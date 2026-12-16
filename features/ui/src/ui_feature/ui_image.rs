use rhi::{Rhi, SampledImageIndex};

pub(crate) struct UiImage<R: Rhi> {
    pub(crate) image: R::Image,
    pub(crate) place: SampledImageIndex,
}
