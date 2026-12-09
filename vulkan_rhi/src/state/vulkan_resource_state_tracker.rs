use crate::buffer::vulkan_buffer::VulkanBuffer;
use crate::command::vulkan_command_buffer::VulkanCommandBuffer;
use crate::image::vulkan_image::VulkanImage;
use crate::state::vulkan_buffer_region_state::VulkanBufferRegionState;
use crate::state::vulkan_buffer_state::VulkanBufferState;
use crate::state::vulkan_image_state::VulkanImageState;
use ash::vk::{Buffer, BufferMemoryBarrier2, DependencyInfo, DeviceSize, Image, ImageMemoryBarrier2};
use parking_lot::Mutex;
use std::collections::HashMap;

pub(crate) struct VulkanResourceStateTracker {
    images: Mutex<HashMap<Image, VulkanImageState>>,
    buffers: Mutex<HashMap<Buffer, Vec<VulkanBufferRegionState>>>,
}

impl VulkanResourceStateTracker {
    pub fn create() -> Self {
        Self {
            images: Mutex::new(HashMap::new()),
            buffers: Mutex::new(HashMap::new()),
        }
    }

    pub fn register_buffer(&self, buffer: &VulkanBuffer) {
        if self.buffers.lock().insert(buffer.handle, Vec::new()).is_some() {
            panic!("Buffer {:?} is already registered", buffer.handle);
        }
    }

    pub fn transition_buffer(
        &self,
        command_buffer: &VulkanCommandBuffer,
        buffer: &VulkanBuffer,
        offset: DeviceSize,
        size: DeviceSize,
        state: VulkanBufferState,
    ) {
        let mut buffers = self.buffers.lock();

        let Some(regions) = buffers.get_mut(&buffer.handle) else {
            panic!("Buffer {:?} is not registered", buffer.handle);
        };

        if size == 0 {
            return;
        }

        let end = offset + size;
        let is_write = state.access.intersects(VulkanBufferState::WRITE_ACCESS);

        let overlaps = |region: &VulkanBufferRegionState| region.offset < end && offset < region.offset + region.size;
        let redundant = |current: VulkanBufferState| {
            !current.access.intersects(VulkanBufferState::WRITE_ACCESS)
                && !is_write
                && current.access.contains(state.access)
                && current.stage.contains(state.stage)
        };
        let barrier = |cut_start: DeviceSize, cut_end: DeviceSize, current: VulkanBufferState| {
            BufferMemoryBarrier2::default()
                .src_stage_mask(current.stage)
                .src_access_mask(current.access)
                .dst_stage_mask(state.stage)
                .dst_access_mask(state.access)
                .buffer(buffer.handle)
                .offset(cut_start)
                .size(cut_end - cut_start)
        };

        let mut pending = command_buffer.pending_buffers.lock();

        if !regions.iter().any(overlaps) {
            pending.push(barrier(offset, end, VulkanBufferState::NONE));
        } else {
            if regions.iter().filter(|region| overlaps(region)).all(|region| redundant(region.state)) {
                return;
            }

            let mut remainder = None;

            regions.retain_mut(|region| {
                if !overlaps(region) {
                    return true;
                }

                let region_end = region.offset + region.size;

                if !redundant(region.state) {
                    pending.push(barrier(region.offset.max(offset), region_end.min(end), region.state));
                }

                if end < region_end {
                    remainder = Some(VulkanBufferRegionState {
                        offset: end,
                        size: region_end - end,
                        state: region.state,
                    });
                }

                if region.offset < offset {
                    region.size = offset - region.offset;

                    return true;
                }

                false
            });

            regions.extend(remainder);
        }

        regions.push(VulkanBufferRegionState { offset, size, state });
    }

    pub fn forget_buffer(&self, buffer: &VulkanBuffer) {
        if self.buffers.lock().remove(&buffer.handle).is_none() {
            panic!("Buffer {:?} is not registered", buffer.handle);
        }
    }

    pub fn register_image(&self, image: &VulkanImage, state: VulkanImageState) {
        if self.images.lock().insert(image.handle, state).is_some() {
            panic!("Image {:?} is already registered", image.handle);
        }
    }

    pub fn transition_image(
        &self,
        command_buffer: &VulkanCommandBuffer,
        image: &VulkanImage,
        state: VulkanImageState,
    ) {
        let mut images = self.images.lock();

        let Some(current) = images.get_mut(&image.handle) else {
            panic!("Image {:?} is not registered", image.handle);
        };

        let writes = current.access.intersects(VulkanImageState::WRITE_ACCESS)
            || state.access.intersects(VulkanImageState::WRITE_ACCESS);

        if current.layout == state.layout && !writes && current.access.contains(state.access) && current.stage.contains(state.stage) {
            return;
        }

        command_buffer.pending_images.lock().push(
            ImageMemoryBarrier2::default()
                .src_stage_mask(current.stage)
                .src_access_mask(current.access)
                .dst_stage_mask(state.stage)
                .dst_access_mask(state.access)
                .old_layout(current.layout)
                .new_layout(state.layout)
                .image(image.handle)
                .subresource_range(image.subresource_range),
        );

        *current = state;
    }

    pub fn flush(&self, command_buffer: &VulkanCommandBuffer) {
        let mut pending_images = command_buffer.pending_images.lock();
        let mut pending_buffers = command_buffer.pending_buffers.lock();

        if pending_images.is_empty() && pending_buffers.is_empty() {
            return;
        }

        let dependency_info = DependencyInfo::default()
            .image_memory_barriers(&pending_images)
            .buffer_memory_barriers(&pending_buffers);

        unsafe {
            command_buffer
                .device
                .handle
                .cmd_pipeline_barrier2(command_buffer.handle, &dependency_info)
        };

        pending_images.clear();
        pending_buffers.clear();
    }

    pub fn forget_image(&self, image: &VulkanImage) {
        if self.images.lock().remove(&image.handle).is_none() {
            panic!("Image {:?} is not registered", image.handle);
        }
    }
}
