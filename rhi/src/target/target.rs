use crate::rhi::Rhi;
use crate::target::present_settings::PresentSettings;
use crate::target::target_error::TargetError;
use math::Extent2D;
use utils::Original;

pub trait Target<Backend: Rhi>: Sized {
    fn create(
        device: &Original<Backend::Device>,
        surface: Backend::RenderSurface,
        settings: PresentSettings,
    ) -> Result<Self, TargetError>;

    fn resize(&mut self, size: Extent2D);

    fn set_settings(&mut self, settings: PresentSettings);

    fn acquire_next_image(&mut self) -> Result<Option<Backend::TargetImage>, TargetError>;

    fn present(&mut self, image: Backend::TargetImage) -> Result<(), TargetError>;

    fn destroy(self) -> Result<(), TargetError>;
}
