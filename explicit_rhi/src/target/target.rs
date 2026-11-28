use crate::explicit_rhi::ExplicitRhi;
use crate::extent::extent_2d::Extent2D;
use crate::target::present_settings::PresentSettings;
use crate::target::target_error::TargetError;
use utils::Original;

pub trait Target<Rhi: ExplicitRhi>: Sized {
    fn create(
        device: &Original<Rhi::Device>,
        surface: Rhi::Surface,
        size: Extent2D,
        settings: PresentSettings,
    ) -> Result<Self, TargetError>;

    fn resize(&mut self, size: Extent2D);

    fn set_settings(&mut self, settings: PresentSettings);

    fn acquire_next_image(&mut self) -> Result<Option<Rhi::TargetImage>, TargetError>;

    fn present(&mut self, image: Rhi::TargetImage) -> Result<(), TargetError>;

    fn destroy(self) -> Result<(), TargetError>;
}
