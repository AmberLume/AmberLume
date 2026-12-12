use ash::vk;
use rhi::BlendOp;

pub(crate) fn vulkan_blend_op(blend_op: BlendOp) -> vk::BlendOp {
    match blend_op {
        BlendOp::Add => vk::BlendOp::ADD,
        BlendOp::Subtract => vk::BlendOp::SUBTRACT,
        BlendOp::ReverseSubtract => vk::BlendOp::REVERSE_SUBTRACT,
        BlendOp::Min => vk::BlendOp::MIN,
        BlendOp::Max => vk::BlendOp::MAX,
    }
}
