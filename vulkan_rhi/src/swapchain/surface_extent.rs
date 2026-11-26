use ash::vk::SurfaceCapabilitiesKHR;
use explicit_rhi::Extent2D;

pub(crate) struct SurfaceExtent;

impl SurfaceExtent {
    pub fn select(capabilities: &SurfaceCapabilitiesKHR, size: Extent2D) -> Extent2D {
        if size.is_empty() {
            return size;
        }

        if capabilities.current_extent.width != u32::MAX {
            return Extent2D {
                width: capabilities.current_extent.width,
                height: capabilities.current_extent.height,
            };
        }

        size.clamp(
            Extent2D {
                width: capabilities.min_image_extent.width,
                height: capabilities.min_image_extent.height,
            },
            Extent2D {
                width: capabilities.max_image_extent.width,
                height: capabilities.max_image_extent.height,
            },
        )
    }
}
