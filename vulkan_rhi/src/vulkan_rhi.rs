use crate::atomic_writes::vulkan_atomic_writes::VulkanAtomicWrites;
use crate::bindless::vulkan_bindless::VulkanBindless;
use crate::buffer::vulkan_buffer::VulkanBuffer;
use crate::command::vulkan_command_buffer::VulkanCommandBuffer;
use crate::compute_pass::vulkan_compute_pass::VulkanComputePass;
use crate::compute_pipeline::vulkan_compute_pipeline::VulkanComputePipeline;
use crate::device::vulkan_device::VulkanDevice;
use crate::device::vulkan_physical_device::VulkanPhysicalDevice;
use crate::direct_storage::vulkan_direct_storage::VulkanDirectStorage;
use crate::frame::vulkan_frame::VulkanFrame;
use crate::frame::vulkan_frame_ring::VulkanFrameRing;
use crate::image::vulkan_image::VulkanImage;
use crate::image::vulkan_image_layer::VulkanImageLayer;
use crate::image::vulkan_image_mip::VulkanImageMip;
use crate::instance::vulkan_instance::VulkanInstance;
use crate::pass::vulkan_pass::VulkanPass;
use crate::pipeline::vulkan_pipeline::VulkanPipeline;
use crate::render_surface::vulkan_window_render_surface::VulkanWindowRenderSurface;
use crate::sampler::vulkan_sampler::VulkanSampler;
use crate::target::vulkan_target::VulkanTarget;
use crate::target::vulkan_target_image::VulkanTargetImage;
use crate::timeline_scope::vulkan_timeline_scope::VulkanTimelineScope;
use rhi::{RenderSurfaceError, Rhi, RhiError, RhiSettings};
use surface::Surface;
use utils::Original;

pub struct VulkanRhi {
    pub(crate) instance: Original<VulkanInstance>,
}

impl Rhi for VulkanRhi {
    type PhysicalDevice = VulkanPhysicalDevice;
    type Device = VulkanDevice;
    type RenderSurface = VulkanWindowRenderSurface;
    type Target = VulkanTarget;
    type TargetImage = VulkanTargetImage;
    type Image = VulkanImage;
    type ImageLayer = VulkanImageLayer;
    type ImageMip = VulkanImageMip;
    type Sampler = VulkanSampler;
    type Buffer = VulkanBuffer;
    type DirectStorage = VulkanDirectStorage;
    type AtomicWrites = VulkanAtomicWrites;
    type Bindless = VulkanBindless;
    type FrameRing = VulkanFrameRing;
    type Frame = VulkanFrame;
    type CommandBuffer = VulkanCommandBuffer;
    type Pass = VulkanPass;
    type Pipeline = VulkanPipeline;
    type ComputePass = VulkanComputePass;
    type ComputePipeline = VulkanComputePipeline;
    type TimelineScope = VulkanTimelineScope;

    fn create(settings: RhiSettings) -> Result<Self, RhiError> {
        let instance = VulkanInstance::create(settings)?;

        Ok(Self {
            instance: Original::create(instance),
        })
    }

    fn physical_devices(&self) -> Result<Vec<VulkanPhysicalDevice>, RhiError> {
        VulkanPhysicalDevice::enumerate(&self.instance)
    }

    fn render_surface(&self, surface: &Surface) -> Result<VulkanWindowRenderSurface, RenderSurfaceError> {
        match surface {
            Surface::Window { surface } => VulkanWindowRenderSurface::create(&self.instance, surface),
        }
    }

    fn destroy(self) {
        self.instance.unwrap().destroy();
    }
}
