use ash::vk::{AccessFlags2, ImageLayout, PipelineStageFlags2};

#[derive(Clone, Copy, PartialEq, Eq)]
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
            | AccessFlags2::SHADER_STORAGE_WRITE.as_raw()
            | AccessFlags2::TRANSFER_WRITE.as_raw()
            | AccessFlags2::HOST_WRITE.as_raw()
            | AccessFlags2::MEMORY_WRITE.as_raw(),
    );

    pub const UNDEFINED: Self = Self {
        layout: ImageLayout::UNDEFINED,
        access: AccessFlags2::NONE,
        stage: PipelineStageFlags2::COLOR_ATTACHMENT_OUTPUT,
    };

    pub const COLOR_ATTACHMENT: Self = Self {
        layout: ImageLayout::COLOR_ATTACHMENT_OPTIMAL,
        access: AccessFlags2::from_raw(
            AccessFlags2::COLOR_ATTACHMENT_READ.as_raw() | AccessFlags2::COLOR_ATTACHMENT_WRITE.as_raw(),
        ),
        stage: PipelineStageFlags2::COLOR_ATTACHMENT_OUTPUT,
    };

    pub const DEPTH_ATTACHMENT: Self = Self {
        layout: ImageLayout::DEPTH_STENCIL_ATTACHMENT_OPTIMAL,
        access: AccessFlags2::from_raw(
            AccessFlags2::DEPTH_STENCIL_ATTACHMENT_READ.as_raw()
                | AccessFlags2::DEPTH_STENCIL_ATTACHMENT_WRITE.as_raw(),
        ),
        stage: PipelineStageFlags2::from_raw(
            PipelineStageFlags2::EARLY_FRAGMENT_TESTS.as_raw()
                | PipelineStageFlags2::LATE_FRAGMENT_TESTS.as_raw(),
        ),
    };

    pub const PRESENT: Self = Self {
        layout: ImageLayout::PRESENT_SRC_KHR,
        access: AccessFlags2::NONE,
        stage: PipelineStageFlags2::COLOR_ATTACHMENT_OUTPUT,
    };

    pub const COPY_DESTINATION: Self = Self {
        layout: ImageLayout::TRANSFER_DST_OPTIMAL,
        access: AccessFlags2::TRANSFER_WRITE,
        stage: PipelineStageFlags2::COPY,
    };

    pub const UPLOADED: Self = Self {
        layout: ImageLayout::SHADER_READ_ONLY_OPTIMAL,
        access: AccessFlags2::NONE,
        stage: PipelineStageFlags2::NONE,
    };

    pub const GRAPHICS_SAMPLED: Self = Self {
        layout: ImageLayout::SHADER_READ_ONLY_OPTIMAL,
        access: AccessFlags2::SHADER_SAMPLED_READ,
        stage: PipelineStageFlags2::from_raw(
            PipelineStageFlags2::VERTEX_SHADER.as_raw() | PipelineStageFlags2::FRAGMENT_SHADER.as_raw(),
        ),
    };

    pub const COMPUTE_SAMPLED: Self = Self {
        layout: ImageLayout::SHADER_READ_ONLY_OPTIMAL,
        access: AccessFlags2::SHADER_SAMPLED_READ,
        stage: PipelineStageFlags2::COMPUTE_SHADER,
    };

    pub const COMPUTE_STORAGE: Self = Self {
        layout: ImageLayout::GENERAL,
        access: AccessFlags2::from_raw(
            AccessFlags2::SHADER_STORAGE_READ.as_raw() | AccessFlags2::SHADER_STORAGE_WRITE.as_raw(),
        ),
        stage: PipelineStageFlags2::COMPUTE_SHADER,
    };
}
