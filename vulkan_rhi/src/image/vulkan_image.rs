use crate::device::vulkan_device::VulkanDevice;
use crate::format::vulkan_format::vulkan_format;
use crate::image::image_description::ImageDescription;
use crate::image::image_view_description::ImageViewDescription;
use crate::vulkan_rhi::VulkanRhi;
use ash::prelude::VkResult;
use ash::vk::{self, ImageSubresourceRange, ImageView, ImageViewCreateInfo};
use explicit_rhi::{Format, Image};
use math::Extent2D;

pub struct VulkanImage {
    description: ImageDescription,

    pub(crate) handle: vk::Image,
    pub(crate) view: ImageView,

    pub(crate) subresource_range: ImageSubresourceRange,
}

impl VulkanImage {
    pub(crate) fn create_from_handle(
        device: &VulkanDevice,
        handle: vk::Image,
        description: ImageDescription,
        view_description: ImageViewDescription,
        name: &str,
    ) -> VkResult<Self> {
        device.name(handle, name);

        let subresource_range = ImageSubresourceRange {
            aspect_mask: view_description.aspect,
            base_mip_level: 0,
            level_count: description.mip_levels,
            base_array_layer: 0,
            layer_count: description.array_layers,
        };

        let create_info = ImageViewCreateInfo::default()
            .image(handle)
            .view_type(view_description.view_type)
            .format(vulkan_format(description.format))
            .subresource_range(subresource_range);

        let view = unsafe { device.handle.create_image_view(&create_info, None) }?;

        device.name(view, &format!("{} view", name));

        Ok(Self {
            description,

            handle,
            view,

            subresource_range,
        })
    }

    pub(crate) fn destroy(self, device: &VulkanDevice) {
        device.resource_state_tracker.forget(&self);

        unsafe { device.handle.destroy_image_view(self.view, None) };
    }
}

impl Image<VulkanRhi> for VulkanImage {
    fn size(&self) -> Extent2D {
        self.description.extent
    }

    fn format(&self) -> Format {
        self.description.format
    }
}
