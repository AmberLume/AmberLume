use crate::bindless::bindless_error::bindless_error;
use crate::bindless::bindless_indices::BindlessIndices;
use crate::bindless::bindless_layout_handle::BindlessLayoutHandle;
use crate::bindless::index_allocator::IndexAllocator;
use crate::command::vulkan_command_buffer::VulkanCommandBuffer;
use crate::device::vulkan_device::VulkanDevice;
use crate::image::vulkan_image::VulkanImage;
use crate::sampler::vulkan_sampler::VulkanSampler;
use crate::state::vulkan_image_state::VulkanImageState;
use crate::vulkan_rhi::VulkanRhi;
use ash::vk::{
    DescriptorImageInfo, DescriptorPool, DescriptorPoolCreateFlags, DescriptorPoolCreateInfo,
    DescriptorPoolSize, DescriptorSet, DescriptorSetAllocateInfo, DescriptorType,
    PipelineBindPoint, WriteDescriptorSet,
};
use logger::info;
use parking_lot::Mutex;
use rhi::{Bindless, BindlessError, SampledImageIndex, SamplerIndex, StorageImageIndex};
use rollback::rollback;
use utils::{Duplicate, Original};

pub struct VulkanBindless {
    device: Duplicate<VulkanDevice>,

    pool: DescriptorPool,
    set: DescriptorSet,

    indices: Mutex<BindlessIndices>,
}

impl Bindless<VulkanRhi> for VulkanBindless {
    #[rollback]
    fn create(device: &Original<VulkanDevice>) -> Result<Self, BindlessError> {
        let limits = device.bindless_limits;

        let pool_sizes = [
            DescriptorPoolSize {
                ty: DescriptorType::SAMPLER,
                descriptor_count: limits.samplers,
            },
            DescriptorPoolSize {
                ty: DescriptorType::SAMPLED_IMAGE,
                descriptor_count: limits.sampled_images,
            },
            DescriptorPoolSize {
                ty: DescriptorType::STORAGE_IMAGE,
                descriptor_count: limits.storage_images,
            },
        ];
        let pool_create_info = DescriptorPoolCreateInfo::default()
            .flags(DescriptorPoolCreateFlags::UPDATE_AFTER_BIND)
            .max_sets(1)
            .pool_sizes(&pool_sizes);

        let pool = rollback!(
            unsafe {
                device
                    .handle
                    .create_descriptor_pool(&pool_create_info, None)
            }
            .map_err(bindless_error)?,
            unsafe { device.handle.destroy_descriptor_pool(pool, None) }
        );

        let set_layouts = [device.bindless_layout.handle];
        let allocate_info = DescriptorSetAllocateInfo::default()
            .descriptor_pool(pool)
            .set_layouts(&set_layouts);

        let set = unsafe { device.handle.allocate_descriptor_sets(&allocate_info) }
            .map_err(bindless_error)?[0];

        device.name(pool, "bindless pool");
        device.name(set, "bindless set");

        let indices = BindlessIndices {
            samplers: IndexAllocator::create(limits.samplers),
            sampled_images: IndexAllocator::create(limits.sampled_images),
            storage_images: IndexAllocator::create(limits.storage_images),
        };

        info!(
            "Bindless created: {} samplers, {} sampled images, {} storage images",
            limits.samplers, limits.sampled_images, limits.storage_images
        );

        Ok(Self {
            device: device.duplicate("bindless"),

            pool,
            set,

            indices: Mutex::new(indices),
        })
    }

    fn bind_sampled(&self, image: &VulkanImage) -> Result<SampledImageIndex, BindlessError> {
        let mut indices = self.indices.lock();

        let index = indices
            .sampled_images
            .acquire()
            .ok_or(BindlessError::OutOfIndices("sampled images"))?;

        let image_infos = [DescriptorImageInfo::default()
            .image_view(image.view)
            .image_layout(VulkanImageState::GRAPHICS_SAMPLED.layout)];
        let write = WriteDescriptorSet::default()
            .dst_set(self.set)
            .dst_binding(BindlessLayoutHandle::SAMPLED_IMAGES)
            .dst_array_element(index)
            .descriptor_type(DescriptorType::SAMPLED_IMAGE)
            .image_info(&image_infos);

        unsafe { self.device.handle.update_descriptor_sets(&[write], &[]) };

        Ok(SampledImageIndex { index })
    }

    fn bind_sampled_mip(
        &self,
        image: &VulkanImage,
        mip: u32,
    ) -> Result<SampledImageIndex, BindlessError> {
        let mut indices = self.indices.lock();

        let index = indices
            .sampled_images
            .acquire()
            .ok_or(BindlessError::OutOfIndices("sampled images"))?;

        let image_infos = [DescriptorImageInfo::default()
            .image_view(image.mip_views[mip as usize])
            .image_layout(VulkanImageState::GRAPHICS_SAMPLED.layout)];
        let write = WriteDescriptorSet::default()
            .dst_set(self.set)
            .dst_binding(BindlessLayoutHandle::SAMPLED_IMAGES)
            .dst_array_element(index)
            .descriptor_type(DescriptorType::SAMPLED_IMAGE)
            .image_info(&image_infos);

        unsafe { self.device.handle.update_descriptor_sets(&[write], &[]) };

        Ok(SampledImageIndex { index })
    }

    fn bind_storage(
        &self,
        image: &VulkanImage,
        mip: u32,
    ) -> Result<StorageImageIndex, BindlessError> {
        let mut indices = self.indices.lock();

        let index = indices
            .storage_images
            .acquire()
            .ok_or(BindlessError::OutOfIndices("storage images"))?;

        let image_infos = [DescriptorImageInfo::default()
            .image_view(image.mip_views[mip as usize])
            .image_layout(VulkanImageState::COMPUTE_STORAGE.layout)];
        let write = WriteDescriptorSet::default()
            .dst_set(self.set)
            .dst_binding(BindlessLayoutHandle::STORAGE_IMAGES)
            .dst_array_element(index)
            .descriptor_type(DescriptorType::STORAGE_IMAGE)
            .image_info(&image_infos);

        unsafe { self.device.handle.update_descriptor_sets(&[write], &[]) };

        Ok(StorageImageIndex { index })
    }

    fn bind_sampler(&self, sampler: &VulkanSampler) -> Result<SamplerIndex, BindlessError> {
        let mut indices = self.indices.lock();

        let index = indices
            .samplers
            .acquire()
            .ok_or(BindlessError::OutOfIndices("samplers"))?;

        let image_infos = [DescriptorImageInfo::default().sampler(sampler.handle)];
        let write = WriteDescriptorSet::default()
            .dst_set(self.set)
            .dst_binding(BindlessLayoutHandle::SAMPLERS)
            .dst_array_element(index)
            .descriptor_type(DescriptorType::SAMPLER)
            .image_info(&image_infos);

        unsafe { self.device.handle.update_descriptor_sets(&[write], &[]) };

        Ok(SamplerIndex { index })
    }

    fn release_sampled(&self, index: SampledImageIndex) {
        self.indices.lock().sampled_images.release(index.index);
    }

    fn release_storage(&self, index: StorageImageIndex) {
        self.indices.lock().storage_images.release(index.index);
    }

    fn release_sampler(&self, index: SamplerIndex) {
        self.indices.lock().samplers.release(index.index);
    }

    fn bind(&self, command_buffer: &mut VulkanCommandBuffer) {
        for bind_point in [PipelineBindPoint::GRAPHICS, PipelineBindPoint::COMPUTE] {
            unsafe {
                self.device.handle.cmd_bind_descriptor_sets(
                    command_buffer.handle,
                    bind_point,
                    self.device.pipeline_layout.handle,
                    0,
                    &[self.set],
                    &[],
                )
            };
        }
    }

    fn destroy(self) {
        unsafe { self.device.handle.destroy_descriptor_pool(self.pool, None) };

        info!("Bindless destroyed");
    }
}
