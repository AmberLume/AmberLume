use ash::prelude::VkResult;
use ash::vk::{DescriptorBindingFlags, DescriptorSetLayout, DescriptorSetLayoutBinding, DescriptorSetLayoutBindingFlagsCreateInfo, DescriptorSetLayoutCreateFlags, DescriptorSetLayoutCreateInfo, DescriptorType, ShaderStageFlags};
use rhi::BindlessLimits;

pub(crate) struct BindlessLayoutHandle {
    pub(crate) handle: DescriptorSetLayout,
}

impl BindlessLayoutHandle {
    pub(crate) const SAMPLERS: u32 = 0;
    pub(crate) const SAMPLED_IMAGES: u32 = 1;
    pub(crate) const STORAGE_IMAGES: u32 = 2;

    pub(crate) fn create(device: &ash::Device, limits: BindlessLimits) -> VkResult<Self> {
        let bindings = [
            DescriptorSetLayoutBinding::default()
                .binding(Self::SAMPLERS)
                .descriptor_type(DescriptorType::SAMPLER)
                .descriptor_count(limits.samplers)
                .stage_flags(ShaderStageFlags::ALL),
            DescriptorSetLayoutBinding::default()
                .binding(Self::SAMPLED_IMAGES)
                .descriptor_type(DescriptorType::SAMPLED_IMAGE)
                .descriptor_count(limits.sampled_images)
                .stage_flags(ShaderStageFlags::ALL),
            DescriptorSetLayoutBinding::default()
                .binding(Self::STORAGE_IMAGES)
                .descriptor_type(DescriptorType::STORAGE_IMAGE)
                .descriptor_count(limits.storage_images)
                .stage_flags(ShaderStageFlags::ALL),
        ];
        let binding_flags = [DescriptorBindingFlags::PARTIALLY_BOUND
            | DescriptorBindingFlags::UPDATE_AFTER_BIND
            | DescriptorBindingFlags::UPDATE_UNUSED_WHILE_PENDING; 3];
        let mut flags_create_info = DescriptorSetLayoutBindingFlagsCreateInfo::default()
            .binding_flags(&binding_flags);
        let create_info = DescriptorSetLayoutCreateInfo::default()
            .flags(DescriptorSetLayoutCreateFlags::UPDATE_AFTER_BIND_POOL)
            .bindings(&bindings)
            .push_next(&mut flags_create_info);

        let handle = unsafe { device.create_descriptor_set_layout(&create_info, None) }?;

        Ok(Self { handle })
    }

    pub(crate) fn destroy(self, device: &ash::Device) {
        unsafe { device.destroy_descriptor_set_layout(self.handle, None) };
    }
}
