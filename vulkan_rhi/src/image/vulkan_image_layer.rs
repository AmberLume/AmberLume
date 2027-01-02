use crate::image::vulkan_image_mip::VulkanImageMip;
use crate::vulkan_rhi::VulkanRhi;
use ash::vk::Image;
use math::Extent2D;
use rhi::{Format, ImageLayer};

pub struct VulkanImageLayer {
    pub(crate) image: Image,
    pub(crate) format: Format,
    pub(crate) extent: Extent2D,
    pub(crate) mips: Vec<VulkanImageMip>,
}

impl ImageLayer<VulkanRhi> for VulkanImageLayer {
    fn mips(&self) -> &[VulkanImageMip] {
        &self.mips
    }
}
