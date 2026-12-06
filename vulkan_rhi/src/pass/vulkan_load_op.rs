use ash::vk::AttachmentLoadOp;
use rhi::LoadOp;

pub(crate) fn vulkan_load_op<T>(load: &LoadOp<T>) -> AttachmentLoadOp {
    match load {
        LoadOp::Clear(_) => AttachmentLoadOp::CLEAR,
        LoadOp::Load => AttachmentLoadOp::LOAD,
        LoadOp::DontCare => AttachmentLoadOp::DONT_CARE,
    }
}
