use crate::device::vulkan_device::VulkanDevice;
use crate::format::vulkan_format::vulkan_format;
use crate::swapchain::swapchain_config::SwapchainConfig;
use crate::vulkan_rhi::VulkanRhi;
use ash::prelude::VkResult;
use ash::vk::{self, ImageAspectFlags, ImageSubresourceRange, ImageView, ImageViewCreateInfo, ImageViewType};
use explicit_rhi::{Format, Image, ResourceStateTracker};
use math::Extent2D;

pub struct VulkanImage {
    pub(crate) handle: vk::Image,
    pub(crate) view: ImageView,

    pub(crate) extent: Extent2D,
    pub(crate) format: Format,
}

impl VulkanImage {
    pub(crate) const SUBRESOURCE_RANGE: ImageSubresourceRange = ImageSubresourceRange {
        aspect_mask: ImageAspectFlags::COLOR,
        base_mip_level: 0,
        level_count: 1,
        base_array_layer: 0,
        layer_count: 1,
    };

    pub(crate) fn wrap(
        device: &VulkanDevice,
        handle: vk::Image,
        config: &SwapchainConfig,
        name: &str,
    ) -> VkResult<Self> {
        let create_info = ImageViewCreateInfo::default()
            .image(handle)
            .view_type(ImageViewType::TYPE_2D)
            .format(vulkan_format(config.present_format.format))
            .subresource_range(Self::SUBRESOURCE_RANGE);

        let view = unsafe { device.handle.create_image_view(&create_info, None) }?;

        device.name(handle, name);
        device.name(view, &format!("{} view", name));

        Ok(Self {
            handle,
            view,

            extent: config.extent,
            format: config.present_format.format,
        })
    }

    pub(crate) fn destroy(self, device: &VulkanDevice) {
        device.resource_state_tracker.forget(&self);

        unsafe { device.handle.destroy_image_view(self.view, None) };
    }
}

impl Image<VulkanRhi> for VulkanImage {
    fn size(&self) -> Extent2D {
        self.extent
    }

    fn format(&self) -> Format {
        self.format
    }
}
