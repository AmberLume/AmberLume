use rhi::SampledImageIndex;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UiPaint {
    Color,
    Image { place: SampledImageIndex },
    Text { place: SampledImageIndex },
}
