use crate::device::device::Device;
use crate::device::physical_device::PhysicalDevice;
use crate::explicit_rhi_error::ExplicitRhiError;
use crate::frame::frame::Frame;
use crate::frame::frame_ring::FrameRing;
use crate::pass::pass::Pass;
use crate::settings::explicit_rhi_settings::ExplicitRhiSettings;
use crate::target::target::Target;
use crate::target::target_image::TargetImage;
use crate::window::surface::Surface;

pub trait ExplicitRhi: Sized {
    type PhysicalDevice: PhysicalDevice<Self>;
    type Device: Device<Self>;
    type Surface: Surface<Self>;
    type Target: Target<Self>;
    type TargetImage: TargetImage<Self>;
    type Image;
    type FrameRing: FrameRing<Self>;
    type Frame: Frame<Self>;
    type CommandBuffer;
    type Pass: Pass<Self>;

    fn create(settings: ExplicitRhiSettings) -> Result<Self, ExplicitRhiError>;

    fn physical_devices(&self) -> Result<Vec<Self::PhysicalDevice>, ExplicitRhiError>;

    fn destroy(self) -> Result<(), ExplicitRhiError>;
}
