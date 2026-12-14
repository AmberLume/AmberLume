use crate::device::vulkan_device::VulkanDevice;
use crate::pipeline::depth::vulkan_compare_op::vulkan_compare_op;
use crate::sampler::sampler_error::sampler_error;
use crate::sampler::vulkan_address_mode::vulkan_address_mode;
use crate::sampler::vulkan_border_color::vulkan_border_color;
use crate::sampler::vulkan_filter::vulkan_filter;
use crate::sampler::vulkan_mipmap_mode::vulkan_mipmap_mode;
use crate::vulkan_rhi::VulkanRhi;
use ash::vk::{self, SamplerCreateInfo};
use rhi::{Sampler, SamplerDescription, SamplerError};
use utils::{Duplicate, Original};

pub struct VulkanSampler {
    device: Duplicate<VulkanDevice>,

    pub(crate) handle: vk::Sampler,
}

impl Sampler<VulkanRhi> for VulkanSampler {
    fn create(
        device: &Original<VulkanDevice>,
        description: SamplerDescription,
        label: &str,
    ) -> Result<Self, SamplerError> {
        let mut create_info = SamplerCreateInfo::default()
            .mag_filter(vulkan_filter(description.mag_filter))
            .min_filter(vulkan_filter(description.min_filter))
            .mipmap_mode(vulkan_mipmap_mode(description.mipmap_mode))
            .address_mode_u(vulkan_address_mode(description.address_mode_u))
            .address_mode_v(vulkan_address_mode(description.address_mode_v))
            .address_mode_w(vulkan_address_mode(description.address_mode_w))
            .mip_lod_bias(description.mip_lod_bias)
            .min_lod(description.min_lod)
            .max_lod(description.max_lod)
            .border_color(vulkan_border_color(description.border_color));

        if let Some(max_anisotropy) = description.max_anisotropy {
            create_info = create_info.anisotropy_enable(true).max_anisotropy(max_anisotropy);
        }

        if let Some(compare_op) = description.compare_op {
            create_info = create_info.compare_enable(true).compare_op(vulkan_compare_op(compare_op));
        }

        let handle = unsafe { device.handle.create_sampler(&create_info, None) }.map_err(sampler_error)?;

        device.name(handle, label);

        Ok(Self {
            device: device.duplicate("sampler"),

            handle,
        })
    }

    fn destroy(self) {
        unsafe { self.device.handle.destroy_sampler(self.handle, None) };
    }
}
