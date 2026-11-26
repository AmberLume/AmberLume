use crate::image::vulkan_image::VulkanImage;
use crate::swapchain::swapchain_image::SwapchainImage;
use crate::swapchain::vulkan_swapchain::VulkanSwapchain;
use crate::vulkan_rhi::VulkanRhi;
use ash::vk::{Semaphore, SwapchainKHR};
use explicit_rhi::TargetImage;
use std::sync::Arc;

pub struct VulkanTargetImage {
    pub(crate) swapchain: SwapchainKHR,
    pub(crate) index: u32,
    pub(crate) swapchain_image: Arc<SwapchainImage>,

    pub(crate) acquire_semaphore: Semaphore,
}

impl VulkanTargetImage {
    pub(crate) fn create(
        swapchain: &VulkanSwapchain,
        index: u32,
        acquire_semaphore: Semaphore,
    ) -> Self {
        Self {
            swapchain: swapchain.swapchain,
            index,
            swapchain_image: swapchain.images[index as usize].clone(),

            acquire_semaphore,
        }
    }
}

impl TargetImage<VulkanRhi> for VulkanTargetImage {
    fn image(&self) -> &VulkanImage {
        &self.swapchain_image.image
    }
}
