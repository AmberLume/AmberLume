use crate::explicit_rhi::ExplicitRhi;
use crate::target::present_settings::PresentSettings;
use crate::target::target_error::TargetError;
use crate::window::window_size::WindowSize;

pub trait Target<Rhi: ExplicitRhi>: Sized {
    fn create(
        device: &Rhi::Device,
        surface: Rhi::Surface,
        settings: PresentSettings,
    ) -> Result<Self, TargetError>;

    fn resize(&mut self, size: WindowSize);

    fn set_settings(&mut self, settings: PresentSettings);

    fn acquire_next_image(&mut self) -> Result<Option<Rhi::TargetImage>, TargetError>;

    fn present(&mut self, image: Rhi::TargetImage) -> Result<(), TargetError>;

    fn destroy(self) -> Result<(), TargetError>;
}
