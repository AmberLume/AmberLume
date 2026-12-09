use crate::device::vulkan_device::VulkanDevice;
use crate::format::vulkan_aspect::vulkan_aspect;
use crate::format::vulkan_format::vulkan_format;
use crate::image::image_error::{allocation_image_error, image_error};
use crate::image::image_view_description::ImageViewDescription;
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
use rhi::{Format, Image, ImageDescription, ImageError};
use utils::{Duplicate, Original};

pub struct VulkanImage {
    pub(crate) device: Duplicate<VulkanDevice>,

    description: ImageDescription,

    pub(crate) handle: vk::Image,
    pub(crate) view: ImageView,
    allocation: Option<Allocation>,

    pub(crate) subresource_range: ImageSubresourceRange,
}

impl VulkanImage {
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

        let view = unsafe { device.handle.create_image_view(&create_info, None) }?;

        device.name(view, &format!("{} view", label));

        Ok(Self {
            device,

            description,

            handle,
            view,
            allocation: None,

            subresource_range,
        })
    }
}

impl Image<VulkanRhi> for VulkanImage {
    fn create(
        device: &Original<VulkanDevice>,
        description: ImageDescription,
        label: &str,
    ) -> Result<Self, ImageError> {
        let create_info = ImageCreateInfo::default()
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

        let handle = unsafe { device.handle.create_image(&create_info, None) }.map_err(image_error)?;

        let requirements = unsafe { device.handle.get_image_memory_requirements(handle) };

        let allocated = device.allocator.lock().allocate(&AllocationCreateDesc {
            name: label,
            requirements,
            location: MemoryLocation::GpuOnly,
            linear: false,
            allocation_scheme: AllocationScheme::GpuAllocatorManaged,
        });

        let allocation = match allocated {
            Ok(allocation) => allocation,
            Err(error) => {
                unsafe { device.handle.destroy_image(handle, None) };

                return Err(allocation_image_error(error));
            }
        };

        if let Err(result) = unsafe {
            device
                .handle
                .bind_image_memory(handle, allocation.memory(), allocation.offset())
        } {
            unsafe { device.handle.destroy_image(handle, None) };

            device.allocator.lock().free(allocation).expect("Failed to free image memory");

            return Err(image_error(result));
        }

        let view_type = match description.array_layers {
            1 => ImageViewType::TYPE_2D,
            _ => ImageViewType::TYPE_2D_ARRAY,
        };
        let view_description = ImageViewDescription { view_type };

        let mut image = match Self::create_from_handle(
            device.duplicate("image"),
            handle,
            description,
            view_description,
            label,
        ) {
            Ok(image) => image,
            Err(result) => {
                unsafe { device.handle.destroy_image(handle, None) };

                device.allocator.lock().free(allocation).expect("Failed to free image memory");

                return Err(image_error(result));
            }
        };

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

    fn size(&self) -> Extent2D {
        self.description.extent
    }

    fn format(&self) -> Format {
        self.description.format
    }

    fn destroy(self) {
        self.device.resource_state_tracker.forget_image(&self);

        unsafe { self.device.handle.destroy_image_view(self.view, None) };

        if let Some(allocation) = self.allocation {
            unsafe { self.device.handle.destroy_image(self.handle, None) };

            self.device.allocator.lock()
                .free(allocation)
                .expect("Failed to free image memory");
        }
    }
}
