use crate::explicit_rhi::ExplicitRhi;
use crate::target::present_settings::PresentSettings;
use crate::target::target_error::TargetError;
use math::Extent2D;
use utils::Original;

pub trait Target<Rhi: ExplicitRhi>: Sized {
    fn create(
        device: &Original<Rhi::Device>,
        surface: Rhi::RenderSurface,
        settings: PresentSettings,
    ) -> Result<Self, TargetError>;

    fn resize(&mut self, size: Extent2D);

    fn set_settings(&mut self, settings: PresentSettings);

    fn acquire_next_image(&mut self) -> Result<Option<Rhi::TargetImage>, TargetError>;

    fn present(&mut self, image: Rhi::TargetImage) -> Result<(), TargetError>;

    fn destroy(self) -> Result<(), TargetError>;
}
