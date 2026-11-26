use crate::command::command_buffer::CommandBuffer;
use crate::device::device::Device;
use crate::device::physical_device::PhysicalDevice;
use crate::explicit_rhi_error::ExplicitRhiError;
use crate::frame::frame::Frame;
use crate::frame::frame_ring::FrameRing;
use crate::image::image::Image;
use crate::pass::pass::Pass;
use crate::settings::explicit_rhi_settings::ExplicitRhiSettings;
use crate::state::resource_state_tracker::ResourceStateTracker;
use crate::target::target::Target;
use crate::target::target_image::TargetImage;
use crate::window::surface::Surface;

pub trait ExplicitRhi: Sized {
    type PhysicalDevice: PhysicalDevice<Self>;
    type Device: Device<Self>;
    type ResourceStateTracker: ResourceStateTracker<Self>;
    type Surface: Surface<Self>;
    type Target: Target<Self>;
    type TargetImage: TargetImage<Self>;
    type Image: Image<Self>;
    type FrameRing: FrameRing<Self>;
    type Frame: Frame<Self>;
    type CommandBuffer: CommandBuffer<Self>;
    type Pass: Pass<Self>;

    fn create(settings: ExplicitRhiSettings) -> Result<Self, ExplicitRhiError>;

    fn physical_devices(&self) -> Result<Vec<Self::PhysicalDevice>, ExplicitRhiError>;

    fn destroy(self) -> Result<(), ExplicitRhiError>;
}
