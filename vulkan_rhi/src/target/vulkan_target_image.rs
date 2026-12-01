use crate::image::vulkan_image::VulkanImage;
use crate::swapchain::swapchain_image::SwapchainImage;
use crate::vulkan_rhi::VulkanRhi;
use ash::vk::Semaphore;
use rhi::TargetImage;
use utils::{Duplicate, Original};

pub struct VulkanTargetImage {
    pub(crate) swapchain_image: Duplicate<SwapchainImage>,
    pub(crate) index: u32,

    pub(crate) acquire_semaphore: Semaphore,
}

impl TargetImage<VulkanRhi> for VulkanTargetImage {
    fn image(&self) -> &Original<VulkanImage> {
        &self.swapchain_image.image
    }
}
