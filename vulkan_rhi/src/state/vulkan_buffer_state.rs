use ash::vk::{AccessFlags2, PipelineStageFlags2};

#[derive(Clone, Copy)]
pub(crate) struct VulkanBufferState {
    pub access: AccessFlags2,
    pub stage: PipelineStageFlags2,
}

impl VulkanBufferState {
    pub const WRITE_ACCESS: AccessFlags2 = AccessFlags2::from_raw(
        AccessFlags2::SHADER_STORAGE_WRITE.as_raw()
            | AccessFlags2::SHADER_WRITE.as_raw()
            | AccessFlags2::TRANSFER_WRITE.as_raw()
            | AccessFlags2::HOST_WRITE.as_raw()
            | AccessFlags2::MEMORY_WRITE.as_raw(),
    );

    pub const NONE: Self = Self {
        access: AccessFlags2::NONE,
        stage: PipelineStageFlags2::NONE,
    };

    pub const COMPUTE_READ: Self = Self {
        access: AccessFlags2::SHADER_STORAGE_READ,
        stage: PipelineStageFlags2::COMPUTE_SHADER,
    };

    pub const COMPUTE_WRITE: Self = Self {
        access: AccessFlags2::from_raw(
            AccessFlags2::SHADER_STORAGE_READ.as_raw() | AccessFlags2::SHADER_STORAGE_WRITE.as_raw(),
        ),
        stage: PipelineStageFlags2::COMPUTE_SHADER,
    };

    pub const GRAPHICS_READ: Self = Self {
        access: AccessFlags2::SHADER_STORAGE_READ,
        stage: PipelineStageFlags2::from_raw(
            PipelineStageFlags2::VERTEX_SHADER.as_raw() | PipelineStageFlags2::FRAGMENT_SHADER.as_raw(),
        ),
    };

    pub const INDIRECT_READ: Self = Self {
        access: AccessFlags2::INDIRECT_COMMAND_READ,
        stage: PipelineStageFlags2::DRAW_INDIRECT,
    };

    pub const INDEX_READ: Self = Self {
        access: AccessFlags2::INDEX_READ,
        stage: PipelineStageFlags2::INDEX_INPUT,
    };

    pub const HOST_READ: Self = Self {
        access: AccessFlags2::HOST_READ,
        stage: PipelineStageFlags2::HOST,
    };

    pub const FILL: Self = Self {
        access: AccessFlags2::TRANSFER_WRITE,
        stage: PipelineStageFlags2::CLEAR,
    };

    pub const UPDATE: Self = Self {
        access: AccessFlags2::TRANSFER_WRITE,
        stage: PipelineStageFlags2::CLEAR,
    };

    pub const COPY_DESTINATION: Self = Self {
        access: AccessFlags2::TRANSFER_WRITE,
        stage: PipelineStageFlags2::COPY,
    };
}
