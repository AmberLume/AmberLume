use ash::vk::PipelineStageFlags2;
use rhi::TimestampStage;

pub(crate) fn vulkan_timestamp_stage(stage: TimestampStage) -> PipelineStageFlags2 {
    match stage {
        TimestampStage::Top => PipelineStageFlags2::TOP_OF_PIPE,
        TimestampStage::Bottom => PipelineStageFlags2::BOTTOM_OF_PIPE,
    }
}
