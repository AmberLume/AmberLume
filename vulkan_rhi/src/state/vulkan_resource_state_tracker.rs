use crate::command::vulkan_command_buffer::VulkanCommandBuffer;
use crate::image::vulkan_image::VulkanImage;
use crate::state::vulkan_image_state::VulkanImageState;
use ash::vk::{DependencyInfo, Image, ImageMemoryBarrier2};
use parking_lot::Mutex;
use std::collections::HashMap;

pub(crate) struct VulkanResourceStateTracker {
    images: Mutex<HashMap<Image, VulkanImageState>>,
    pending: Mutex<Vec<ImageMemoryBarrier2<'static>>>,
}

impl VulkanResourceStateTracker {
    pub fn create() -> Self {
        Self {
            images: Mutex::new(HashMap::new()),
            pending: Mutex::new(Vec::new()),
        }
    }

    pub fn register(&self, image: &VulkanImage, state: VulkanImageState) {
        if self.images.lock().insert(image.handle, state).is_some() {
            panic!("Image {:?} is already registered", image.handle);
        }
    }

    pub fn transition(&self, image: &VulkanImage, state: VulkanImageState) {
        let mut images = self.images.lock();

        let Some(current) = images.get_mut(&image.handle) else {
            panic!("Image {:?} is not registered", image.handle);
        };

        let writes = current.access.intersects(VulkanImageState::WRITE_ACCESS)
            || state.access.intersects(VulkanImageState::WRITE_ACCESS);

        if current.layout == state.layout && !writes && current.access.contains(state.access) && current.stage.contains(state.stage) {
            return;
        }

        self.pending.lock().push(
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
        let mut pending = self.pending.lock();

        if pending.is_empty() {
            return;
        }

        let dependency_info = DependencyInfo::default()
            .image_memory_barriers(&pending);

        unsafe {
            command_buffer
                .device
                .handle
                .cmd_pipeline_barrier2(command_buffer.handle, &dependency_info)
        };

        pending.clear();
    }

    pub fn forget(&self, image: &VulkanImage) {
        if self.images.lock().remove(&image.handle).is_none() {
            panic!("Image {:?} is not registered", image.handle);
        }
    }
}
