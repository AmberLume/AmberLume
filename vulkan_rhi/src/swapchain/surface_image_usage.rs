use crate::image::vulkan_image_usage::vulkan_image_usage;
use ash::vk::SurfaceCapabilitiesKHR;
use rhi::{ImageUsage, TargetError};

pub(crate) struct SurfaceImageUsage;

impl SurfaceImageUsage {
    pub fn select(
        capabilities: &SurfaceCapabilitiesKHR,
        usage: ImageUsage,
    ) -> Result<ImageUsage, TargetError> {
        let flags = vulkan_image_usage(usage);

        if flags.is_empty() {
            return Err(TargetError::Unsupported("no image usage".into()));
        }

        if !capabilities.supported_usage_flags.contains(flags) {
            return Err(TargetError::Unsupported(format!(
                "image usage {:?}, supported: {:?}",
                flags, capabilities.supported_usage_flags
            )));
        }

        Ok(usage)
    }
}
