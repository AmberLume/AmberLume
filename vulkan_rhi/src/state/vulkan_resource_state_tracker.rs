use crate::command::vulkan_command_buffer::VulkanCommandBuffer;
use crate::image::vulkan_image::VulkanImage;
use crate::state::vulkan_image_state::VulkanImageState;
use crate::vulkan_rhi::VulkanRhi;
use ash::vk::{DependencyInfo, Image, ImageMemoryBarrier2};
use explicit_rhi::{ImageState, ResourceStateTracker};
use parking_lot::Mutex;
use std::collections::HashMap;

pub struct VulkanResourceStateTracker {
    images: Mutex<HashMap<Image, VulkanImageState>>,
    pending: Mutex<HashMap<Image, VulkanImageState>>,
}

impl ResourceStateTracker<VulkanRhi> for VulkanResourceStateTracker {
    fn create() -> Self {
        Self {
            images: Mutex::new(HashMap::new()),
            pending: Mutex::new(HashMap::new()),
        }
    }

    fn register(&self, image: &VulkanImage, state: ImageState) {
        self.images.lock().insert(image.handle, VulkanImageState::create(state));
    }

    fn transition(&self, image: &VulkanImage, state: ImageState) {
        self.pending.lock().insert(image.handle, VulkanImageState::create(state));
    }

    fn flush(&self, command_buffer: &mut VulkanCommandBuffer) {
        let mut images = self.images.lock();
        let mut pending = self.pending.lock();

        let mut barriers = Vec::with_capacity(pending.len());

        for (image, next) in pending.drain() {
            let Some(current) = images.get_mut(&image) else { continue };

            let writes = current.access.intersects(VulkanImageState::WRITE_ACCESS)
                || next.access.intersects(VulkanImageState::WRITE_ACCESS);

            if current.layout == next.layout && !writes && current.access.contains(next.access) && current.stage.contains(next.stage) {
                continue;
            }

            barriers.push(
                ImageMemoryBarrier2::default()
                    .src_stage_mask(current.stage)
                    .src_access_mask(current.access)
                    .dst_stage_mask(next.stage)
                    .dst_access_mask(next.access)
                    .old_layout(current.layout)
                    .new_layout(next.layout)
                    .image(image)
                    .subresource_range(VulkanImage::SUBRESOURCE_RANGE),
            );

            *current = next;
        }

        if barriers.is_empty() {
            return;
        }

        let dependency_info = DependencyInfo::default().image_memory_barriers(&barriers);

        unsafe {
            command_buffer
                .device
                .handle
                .cmd_pipeline_barrier2(command_buffer.handle, &dependency_info)
        };
    }

    fn forget(&self, image: &VulkanImage) {
        self.images.lock().remove(&image.handle);
        self.pending.lock().remove(&image.handle);
    }
}
