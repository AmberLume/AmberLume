use crate::command::vulkan_command_buffer::VulkanCommandBuffer;
use crate::device::vulkan_device::VulkanDevice;
use crate::format::vulkan_aspect::vulkan_aspect;
use crate::format::vulkan_format::vulkan_format;
use crate::image::image_error::{allocation_image_error, image_error};
use crate::image::image_view_description::ImageViewDescription;
use crate::image::vulkan_image_access::vulkan_image_access;
use crate::image::vulkan_image_layer::VulkanImageLayer;
use crate::image::vulkan_image_mip::VulkanImageMip;
use crate::image::vulkan_image_usage::vulkan_image_usage;
use crate::state::vulkan_image_state::VulkanImageState;
use crate::vulkan_rhi::VulkanRhi;
use ash::prelude::VkResult;
use ash::vk::{
    self, AccessFlags2, Extent3D, ImageCreateInfo, ImageLayout, ImageSubresourceRange,
    ImageTiling, ImageType, ImageView, ImageViewCreateInfo, ImageViewType, PipelineStageFlags2,
    SampleCountFlags, SharingMode,
};
use gpu_allocator::MemoryLocation;
use gpu_allocator::vulkan::{Allocation, AllocationCreateDesc, AllocationScheme};
use math::Extent2D;
use rhi::{Format, Image, ImageAccess, ImageDescription, ImageError};
use rollback::rollback;
use utils::Duplicate;

pub struct VulkanImage {
    pub(crate) device: Duplicate<VulkanDevice>,

    description: ImageDescription,

    pub(crate) handle: vk::Image,
    pub(crate) view: ImageView,
    layers: Vec<VulkanImageLayer>,
    allocation: Option<Allocation>,

    pub(crate) subresource_range: ImageSubresourceRange,
}

impl VulkanImage {
    #[rollback]
    pub(crate) fn create_from_handle(
        device: Duplicate<VulkanDevice>,
        handle: vk::Image,
        description: ImageDescription,
        view_description: ImageViewDescription,
        label: &str,
    ) -> VkResult<Self> {
        device.name(handle, label);

        let subresource_range = ImageSubresourceRange {
            aspect_mask: vulkan_aspect(description.format),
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

        let view = rollback!(
            unsafe { device.handle.create_image_view(&create_info, None) }?,
            unsafe { device.handle.destroy_image_view(view, None) }
        );

        device.name(view, &format!("{} view", label));

        let mip_views: Vec<ImageView> = (0..description.array_layers * description.mip_levels).map(|index| {
            let mip_range = ImageSubresourceRange {
                base_mip_level: index % description.mip_levels,
                level_count: 1,
                base_array_layer: index / description.mip_levels,
                layer_count: 1,
                ..subresource_range
            };
            let mip_create_info = create_info
                .view_type(ImageViewType::TYPE_2D)
                .subresource_range(mip_range);

            rollback!(
                unsafe { device.handle.create_image_view(&mip_create_info, None) }?,
                |mip_view| unsafe { device.handle.destroy_image_view(mip_view, None) },
            )
        }).collect();

        for (index, mip_view) in mip_views.iter().enumerate() {
            let layer = index as u32 / description.mip_levels;
            let mip = index as u32 % description.mip_levels;

            device.name(*mip_view, &format!("{} layer {} mip {} view", label, layer, mip));
        }

        let layers = mip_views
            .chunks(description.mip_levels as usize)
            .map(|views| VulkanImageLayer {
                image: handle,
                format: description.format,
                extent: description.extent,
                mips: views.iter().map(|view| VulkanImageMip { view: *view }).collect(),
            })
            .collect();

        Ok(Self {
            device,

            description,

            handle,
            view,
            layers,
            allocation: None,

            subresource_range,
        })
    }
}

impl Image<VulkanRhi> for VulkanImage {
    #[rollback]
    fn create(
        device: &Duplicate<VulkanDevice>,
        description: ImageDescription,
        label: &str,
    ) -> Result<Self, ImageError> {
        let queue_families = device.physical_device.queue_families;
        let concurrent_families = queue_families
            .transfer
            .filter(|_| description.usage.upload)
            .map(|transfer| [queue_families.graphics, transfer]);

        let mut create_info = ImageCreateInfo::default()
            .image_type(ImageType::TYPE_2D)
            .format(vulkan_format(description.format))
            .extent(Extent3D {
                width: description.extent.width,
                height: description.extent.height,
                depth: 1,
            })
            .mip_levels(description.mip_levels)
            .array_layers(description.array_layers)
            .samples(SampleCountFlags::TYPE_1)
            .tiling(ImageTiling::OPTIMAL)
            .usage(vulkan_image_usage(description.usage))
            .sharing_mode(SharingMode::EXCLUSIVE)
            .initial_layout(ImageLayout::UNDEFINED);

        if let Some(families) = &concurrent_families {
            create_info = create_info
                .sharing_mode(SharingMode::CONCURRENT)
                .queue_family_indices(families);
        }

        let handle = rollback!(
            unsafe { device.handle.create_image(&create_info, None) }.map_err(image_error)?,
            unsafe { device.handle.destroy_image(handle, None) }
        );

        let requirements = unsafe { device.handle.get_image_memory_requirements(handle) };

        let allocated = device.allocator.lock().allocate(&AllocationCreateDesc {
            name: label,
            requirements,
            location: MemoryLocation::GpuOnly,
            linear: false,
            allocation_scheme: AllocationScheme::GpuAllocatorManaged,
        });

        let allocation = rollback!(
            allocated.map_err(allocation_image_error)?,
            device.allocator.lock().free(allocation).expect("Failed to free image memory")
        );

        unsafe {
            device
                .handle
                .bind_image_memory(handle, allocation.memory(), allocation.offset())
        }
        .map_err(image_error)?;

        let view_type = match description.array_layers {
            1 => ImageViewType::TYPE_2D,
            _ => ImageViewType::TYPE_2D_ARRAY,
        };
        let view_description = ImageViewDescription { view_type };

        let mut image = Self::create_from_handle(
            device.duplicate("image"),
            handle,
            description,
            view_description,
            label,
        )
        .map_err(image_error)?;

        image.allocation = Some(allocation);

        device.resource_state_tracker.register_image(
            &image,
            VulkanImageState {
                layout: ImageLayout::UNDEFINED,
                access: AccessFlags2::NONE,
                stage: PipelineStageFlags2::NONE,
            },
        );

        Ok(image)
    }

    fn access(&self, command_buffer: &mut VulkanCommandBuffer, access: ImageAccess) {
        self.device.resource_state_tracker.transition_image(
            command_buffer,
            self,
            0..self.subresource_range.level_count,
            vulkan_image_access(access),
        );
    }

    fn access_mip(&self, command_buffer: &mut VulkanCommandBuffer, mip: u32, access: ImageAccess) {
        self.device.resource_state_tracker.transition_image(
            command_buffer,
            self,
            mip..mip + 1,
            vulkan_image_access(access),
        );
    }

    fn size(&self) -> Extent2D {
        self.description.extent
    }

    fn format(&self) -> Format {
        self.description.format
    }

    fn layers(&self) -> &[VulkanImageLayer] {
        &self.layers
    }

    fn destroy(self) {
        self.device.resource_state_tracker.forget_image(&self);

        for layer in &self.layers {
            for mip in &layer.mips {
                unsafe { self.device.handle.destroy_image_view(mip.view, None) };
            }
        }

        unsafe { self.device.handle.destroy_image_view(self.view, None) };

        if let Some(allocation) = self.allocation {
            unsafe { self.device.handle.destroy_image(self.handle, None) };

            self.device.allocator.lock()
                .free(allocation)
                .expect("Failed to free image memory");
        }
    }
}
