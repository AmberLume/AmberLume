use ash::vk::PresentModeKHR;
use explicit_rhi::PresentMode;

pub(crate) fn vulkan_present_mode(present_mode: PresentMode) -> PresentModeKHR {
    match present_mode {
        PresentMode::Fifo => PresentModeKHR::FIFO,
        PresentMode::Mailbox => PresentModeKHR::MAILBOX,
        PresentMode::Immediate => PresentModeKHR::IMMEDIATE,
    }
}
