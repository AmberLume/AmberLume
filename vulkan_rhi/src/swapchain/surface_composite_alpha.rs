use crate::swapchain::vulkan_composite_alpha::vulkan_composite_alpha;
use ash::vk::{CompositeAlphaFlagsKHR, SurfaceCapabilitiesKHR};
use explicit_rhi::{CompositeAlpha, TargetError};

pub(crate) struct SurfaceCompositeAlpha;

impl SurfaceCompositeAlpha {
    pub fn select(
        capabilities: &SurfaceCapabilitiesKHR,
        composite_alphas: &[CompositeAlpha],
    ) -> Result<CompositeAlphaFlagsKHR, TargetError> {
        composite_alphas
            .iter()
            .map(|&composite_alpha| vulkan_composite_alpha(composite_alpha))
            .find(|&composite_alpha| capabilities.supported_composite_alpha.contains(composite_alpha))
            .ok_or_else(|| {
                TargetError::Unsupported(format!(
                    "none of the composite alphas {:?}, supported: {:?}",
                    composite_alphas, capabilities.supported_composite_alpha,
                ))
            })
    }
}
