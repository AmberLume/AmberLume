use crate::buffer::buffer_error::{allocation_buffer_error, buffer_error};
use crate::buffer::vulkan_buffer_state::vulkan_buffer_state;
use crate::buffer::vulkan_buffer_usage::vulkan_buffer_usage;
use crate::buffer::vulkan_memory_location::vulkan_memory_location;
use crate::command::vulkan_command_buffer::VulkanCommandBuffer;
use crate::device::vulkan_device::VulkanDevice;
use crate::image::vulkan_image::VulkanImage;
use crate::state::vulkan_buffer_state::VulkanBufferState;
use crate::state::vulkan_image_state::VulkanImageState;
use crate::vulkan_rhi::VulkanRhi;
use ash::vk::{
    self, BufferCopy, BufferCreateInfo, BufferDeviceAddressInfo, BufferImageCopy, BufferUsageFlags, Extent3D,
    ImageSubresourceLayers, Offset3D, SharingMode,
};
use gpu_allocator::vulkan::{Allocation, AllocationCreateDesc, AllocationScheme};
use rhi::{Buffer, BufferAccess, BufferDescription, BufferError, Image, MemoryLocation};
use rollback::rollback;
use std::ops::Range;
use std::ptr::copy_nonoverlapping;
use std::slice::from_raw_parts;
use utils::{Duplicate, Original};

pub struct VulkanBuffer {
    pub(crate) device: Duplicate<VulkanDevice>,

    description: BufferDescription,

    pub(crate) handle: vk::Buffer,
    pub(crate) allocation: Allocation,
    address: u64,
}

impl Buffer<VulkanRhi> for VulkanBuffer {
    #[rollback]
    fn create(
        device: &Original<VulkanDevice>,
        description: BufferDescription,
        label: &str,
    ) -> Result<Self, BufferError> {
        let queue_families = device.physical_device.queue_families;
        let concurrent_families = queue_families
            .transfer
            .map(|transfer| [queue_families.graphics, transfer]);

        let mut create_info = BufferCreateInfo::default()
            .size(description.size)
            .usage(vulkan_buffer_usage(description.usage) | BufferUsageFlags::SHADER_DEVICE_ADDRESS)
            .sharing_mode(SharingMode::EXCLUSIVE);

        if let Some(families) = &concurrent_families {
            create_info = create_info
                .sharing_mode(SharingMode::CONCURRENT)
                .queue_family_indices(families);
        }

        let handle = rollback!(
            unsafe { device.handle.create_buffer(&create_info, None) }.map_err(buffer_error)?,
            unsafe { device.handle.destroy_buffer(handle, None) }
        );

        let requirements = unsafe { device.handle.get_buffer_memory_requirements(handle) };

        let allocated = device.allocator.lock().allocate(&AllocationCreateDesc {
            name: label,
            requirements,
            location: vulkan_memory_location(description.location),
            linear: true,
            allocation_scheme: AllocationScheme::GpuAllocatorManaged,
        });

        let allocation = rollback!(
            allocated.map_err(allocation_buffer_error)?,
            device
                .allocator
                .lock()
                .free(allocation)
                .expect("Failed to free buffer memory")
        );

        unsafe {
            device
                .handle
                .bind_buffer_memory(handle, allocation.memory(), allocation.offset())
        }
        .map_err(buffer_error)?;

        let address_info = BufferDeviceAddressInfo::default().buffer(handle);
        let address = unsafe { device.handle.get_buffer_device_address(&address_info) };

        device.name(handle, label);

        let buffer = Self {
            device: device.duplicate("buffer"),

            description,

            handle,
            allocation,
            address,
        };

        device.resource_state_tracker.register_buffer(&buffer);

        Ok(buffer)
    }

    fn write(&self, offset: u64, data: &[u8]) {
        match self.description.location {
            MemoryLocation::CpuToGpu | MemoryLocation::GpuToCpu => {
                let size = data.len();

                assert!(
                    offset + size as u64 <= self.description.size,
                    "Write of {} bytes at {} is out of a buffer of {} bytes",
                    size,
                    offset,
                    self.description.size
                );

                let mapped = self
                    .allocation
                    .mapped_ptr()
                    .expect("Host-visible memory is mapped");

                unsafe {
                    let target = mapped.as_ptr().cast::<u8>().add(offset as usize);

                    copy_nonoverlapping(data.as_ptr(), target, size)
                };
            }
            MemoryLocation::GpuOnly => panic!("GpuOnly memory is written through DirectStorage"),
        }
    }

    fn read(&self, offset: u64, size: u64) -> &[u8] {
        match self.description.location {
            MemoryLocation::CpuToGpu | MemoryLocation::GpuToCpu => {
                assert!(
                    offset + size <= self.description.size,
                    "Read of {} bytes at {} is out of a buffer of {} bytes",
                    size,
                    offset,
                    self.description.size
                );

                let mapped = self
                    .allocation
                    .mapped_ptr()
                    .expect("Host-visible memory is mapped");

                unsafe {
                    let source = mapped.as_ptr().cast::<u8>().add(offset as usize);

                    from_raw_parts(source, size as usize)
                }
            }
            MemoryLocation::GpuOnly => panic!("GpuOnly memory is not seen by the CPU"),
        }
    }

    fn copy(
        &self,
        command_buffer: &mut VulkanCommandBuffer,
        source_offset: u64,
        size: u64,
        destination: &VulkanBuffer,
        destination_offset: u64,
    ) {
        let region = BufferCopy::default()
            .src_offset(source_offset)
            .dst_offset(destination_offset)
            .size(size);

        unsafe {
            self.device.handle.cmd_copy_buffer(
                command_buffer.handle,
                self.handle,
                destination.handle,
                &[region],
            )
        };
    }

    fn copy_to_image(
        &self,
        command_buffer: &mut VulkanCommandBuffer,
        source_offset: u64,
        destination: &VulkanImage,
        mip_level: u32,
        rows: Range<u32>,
    ) {
        let tracker = &self.device.resource_state_tracker;

        tracker.transition_image(command_buffer, destination, mip_level..mip_level + 1, VulkanImageState::COPY_DESTINATION);
        tracker.flush(command_buffer);

        let extent = destination.size();
        let subresource = ImageSubresourceLayers::default()
            .aspect_mask(destination.subresource_range.aspect_mask)
            .mip_level(mip_level)
            .base_array_layer(0)
            .layer_count(destination.subresource_range.layer_count);
        let region = BufferImageCopy::default()
            .buffer_offset(source_offset)
            .image_subresource(subresource)
            .image_offset(Offset3D {
                x: 0,
                y: rows.start as i32,
                z: 0,
            })
            .image_extent(Extent3D {
                width: (extent.width >> mip_level).max(1),
                height: rows.end - rows.start,
                depth: 1,
            });

        unsafe {
            self.device.handle.cmd_copy_buffer_to_image(
                command_buffer.handle,
                self.handle,
                destination.handle,
                VulkanImageState::COPY_DESTINATION.layout,
                &[region],
            )
        };
    }

    fn fill(&self, command_buffer: &mut VulkanCommandBuffer, offset: u64, size: u64, value: u32) {
        let tracker = &self.device.resource_state_tracker;

        tracker.transition_buffer(command_buffer, self, offset, size, VulkanBufferState::FILL);
        tracker.flush(command_buffer);

        unsafe {
            self.device
                .handle
                .cmd_fill_buffer(command_buffer.handle, self.handle, offset, size, value)
        };
    }

    fn access(&self, command_buffer: &mut VulkanCommandBuffer, offset: u64, size: u64, access: BufferAccess) {
        self.device
            .resource_state_tracker
            .transition_buffer(command_buffer, self, offset, size, vulkan_buffer_state(access));
    }

    fn size(&self) -> u64 {
        self.description.size
    }

    fn address(&self) -> u64 {
        self.address
    }

    fn destroy(self) {
        self.device.resource_state_tracker.forget_buffer(&self);

        unsafe { self.device.handle.destroy_buffer(self.handle, None) };

        self.device
            .allocator
            .lock()
            .free(self.allocation)
            .expect("Failed to free buffer memory");
    }
}
