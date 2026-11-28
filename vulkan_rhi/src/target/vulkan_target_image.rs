use crate::image::vulkan_image::VulkanImage;
use crate::swapchain::vulkan_swapchain::VulkanSwapchain;
use crate::vulkan_rhi::VulkanRhi;
use ash::vk::Semaphore;
use explicit_rhi::TargetImage;
use utils::{Duplicate, Original};

pub struct VulkanTargetImage {
    pub(crate) swapchain: Duplicate<VulkanSwapchain>,
    pub(crate) index: u32,

    pub(crate) acquire_semaphore: Semaphore,
}

impl VulkanTargetImage {
    pub(crate) fn create(
        swapchain: &Original<VulkanSwapchain>,
        index: u32,
        acquire_semaphore: Semaphore,
    ) -> Self {
        Self {
            swapchain: swapchain.duplicate("target image"),
            index,

            acquire_semaphore,
        }
    }
}

impl TargetImage<VulkanRhi> for VulkanTargetImage {
    fn image(&self) -> &VulkanImage {
        &self.swapchain.images[self.index as usize].image
    }
}
