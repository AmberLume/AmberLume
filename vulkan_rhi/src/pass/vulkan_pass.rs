use crate::command::vulkan_command_buffer::VulkanCommandBuffer;
use crate::image::vulkan_image::VulkanImage;
use crate::state::vulkan_image_state::VulkanImageState;
use crate::vulkan_rhi::VulkanRhi;
use ash::vk::{AttachmentLoadOp, AttachmentStoreOp, ClearColorValue, ClearValue, Extent2D, ImageLayout, Offset2D, Rect2D, RenderingAttachmentInfo, RenderingInfo};
use rhi::{Image, LoadOp, Pass, StoreOp};

pub struct VulkanPass;

impl Pass<VulkanRhi> for VulkanPass {
    fn begin(
        command_buffer: &mut VulkanCommandBuffer,
        image: &VulkanImage,
        load: LoadOp,
        store: StoreOp,
    ) -> Self {
        let load_op = match load {
            LoadOp::Clear(_) => AttachmentLoadOp::CLEAR,
            LoadOp::Load => AttachmentLoadOp::LOAD,
            LoadOp::DontCare => AttachmentLoadOp::DONT_CARE,
        };
        let clear_value = match load {
            LoadOp::Clear(color) => ClearValue {
                color: ClearColorValue {
                    float32: [color.red, color.green, color.blue, color.alpha],
                },
            },
            LoadOp::Load | LoadOp::DontCare => ClearValue::default(),
        };
        let store_op = match store {
            StoreOp::Store => AttachmentStoreOp::STORE,
            StoreOp::DontCare => AttachmentStoreOp::DONT_CARE,
        };

        let color_attachments = [RenderingAttachmentInfo::default()
            .image_view(image.view)
            .image_layout(ImageLayout::COLOR_ATTACHMENT_OPTIMAL)
            .load_op(load_op)
            .store_op(store_op)
            .clear_value(clear_value)];
        let render_area = Rect2D {
            offset: Offset2D { x: 0, y: 0 },
            extent: Extent2D {
                width: image.size().width,
                height: image.size().height,
            },
        };
        let rendering_info = RenderingInfo::default()
            .render_area(render_area)
            .layer_count(1)
            .color_attachments(&color_attachments);

        let tracker = &command_buffer.device.resource_state_tracker;

        tracker.transition(command_buffer, image, VulkanImageState::COLOR_ATTACHMENT);
        tracker.flush(command_buffer);

        unsafe {
            command_buffer
                .device
                .handle
                .cmd_begin_rendering(command_buffer.handle, &rendering_info)
        };

        Self
    }

    fn end(self, command_buffer: &mut VulkanCommandBuffer) {
        unsafe { command_buffer.device.handle.cmd_end_rendering(command_buffer.handle) };
    }
}
