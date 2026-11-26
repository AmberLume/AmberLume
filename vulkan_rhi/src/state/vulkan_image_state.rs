use ash::vk::{AccessFlags2, ImageLayout, PipelineStageFlags2};
use explicit_rhi::ImageState;

#[derive(Clone, Copy)]
pub(crate) struct VulkanImageState {
    pub layout: ImageLayout,
    pub access: AccessFlags2,
    pub stage: PipelineStageFlags2,
}

impl VulkanImageState {
    pub const WRITE_ACCESS: AccessFlags2 = AccessFlags2::from_raw(
        AccessFlags2::DEPTH_STENCIL_ATTACHMENT_WRITE.as_raw()
            | AccessFlags2::COLOR_ATTACHMENT_WRITE.as_raw()
            | AccessFlags2::SHADER_WRITE.as_raw()
            | AccessFlags2::TRANSFER_WRITE.as_raw()
            | AccessFlags2::HOST_WRITE.as_raw()
            | AccessFlags2::MEMORY_WRITE.as_raw(),
    );

    pub fn create(state: ImageState) -> Self {
        match state {
            ImageState::Undefined => Self {
                layout: ImageLayout::UNDEFINED,
                access: AccessFlags2::NONE,
                stage: PipelineStageFlags2::COLOR_ATTACHMENT_OUTPUT,
            },
            ImageState::ColorAttachment => Self {
                layout: ImageLayout::COLOR_ATTACHMENT_OPTIMAL,
                access: AccessFlags2::COLOR_ATTACHMENT_READ | AccessFlags2::COLOR_ATTACHMENT_WRITE,
                stage: PipelineStageFlags2::COLOR_ATTACHMENT_OUTPUT,
            },
            ImageState::Present => Self {
                layout: ImageLayout::PRESENT_SRC_KHR,
                access: AccessFlags2::NONE,
                stage: PipelineStageFlags2::COLOR_ATTACHMENT_OUTPUT,
            },
        }
    }
}
