use rhi::Rhi;
use utils::Duplicate;

pub(crate) enum ImageResourceEntry<R: Rhi> {
    Transient { image: R::Image },
    Imported { image: Duplicate<R::Image> },
}
