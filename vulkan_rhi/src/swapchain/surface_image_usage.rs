use ash::vk::{ImageUsageFlags, SurfaceCapabilitiesKHR};
use explicit_rhi::{ImageUsage, TargetError};

pub(crate) struct SurfaceImageUsage;

impl SurfaceImageUsage {
    pub fn select(capabilities: &SurfaceCapabilitiesKHR, usage: ImageUsage) -> Result<ImageUsageFlags, TargetError> {
        let mut flags = ImageUsageFlags::empty();

        if usage.color_attachment {
            flags |= ImageUsageFlags::COLOR_ATTACHMENT;
        }

        if flags.is_empty() {
            return Err(TargetError::Unsupported("no image usage".into()));
        }

        if !capabilities.supported_usage_flags.contains(flags) {
            return Err(TargetError::Unsupported(format!(
                "image usage {:?}, supported: {:?}",
                flags, capabilities.supported_usage_flags
            )));
        }

        Ok(flags)
    }
}
