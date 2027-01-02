use crate::atomic_writes::atomic_writes::AtomicWrites;
use crate::bindless::bindless::Bindless;
use crate::buffer::buffer::Buffer;
use crate::command::command_buffer::CommandBuffer;
use crate::compute_pass::compute_pass::ComputePass;
use crate::compute_pipeline::compute_pipeline::ComputePipeline;
use crate::device::device::Device;
use crate::device::physical_device::PhysicalDevice;
use crate::direct_storage::direct_storage::DirectStorage;
use crate::frame::frame::Frame;
use crate::frame::frame_ring::FrameRing;
use crate::image::image::Image;
use crate::image::image_layer::ImageLayer;
use crate::pass::pass::Pass;
use crate::pipeline::pipeline::Pipeline;
use crate::render_surface::render_surface::RenderSurface;
use crate::render_surface::render_surface_error::RenderSurfaceError;
use crate::rhi_error::RhiError;
use crate::sampler::sampler::Sampler;
use crate::settings::rhi_settings::RhiSettings;
use crate::target::target::Target;
use crate::target::target_image::TargetImage;
use crate::timeline_scope::timeline_scope::TimelineScope;
use surface::Surface;

pub trait Rhi: Sized + 'static {
    type PhysicalDevice: PhysicalDevice<Self>;
    type Device: Device<Self>;
    type RenderSurface: RenderSurface<Self>;
    type Target: Target<Self>;
    type TargetImage: TargetImage<Self>;
    type Image: Image<Self>;
    type ImageLayer: ImageLayer<Self>;
    type ImageMip;
    type Sampler: Sampler<Self>;
    type Buffer: Buffer<Self>;
    type DirectStorage: DirectStorage<Self>;
    type AtomicWrites: AtomicWrites<Self>;
    type Bindless: Bindless<Self>;
    type FrameRing: FrameRing<Self>;
    type Frame: Frame<Self>;
    type CommandBuffer: CommandBuffer<Self>;
    type Pass: Pass<Self>;
    type Pipeline: Pipeline<Self>;
    type ComputePass: ComputePass<Self>;
    type ComputePipeline: ComputePipeline<Self>;
    type TimelineScope: TimelineScope<Self>;

    fn create(settings: RhiSettings) -> Result<Self, RhiError>;

    fn physical_devices(&self) -> Result<Vec<Self::PhysicalDevice>, RhiError>;

    fn render_surface(&self, surface: &Surface) -> Result<Self::RenderSurface, RenderSurfaceError>;

    fn destroy(self);
}
