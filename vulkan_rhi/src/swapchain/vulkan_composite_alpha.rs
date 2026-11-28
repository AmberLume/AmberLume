use ash::vk::CompositeAlphaFlagsKHR;
use explicit_rhi::CompositeAlpha;

pub(crate) fn vulkan_composite_alpha(composite_alpha: CompositeAlpha) -> CompositeAlphaFlagsKHR {
    match composite_alpha {
        CompositeAlpha::Opaque => CompositeAlphaFlagsKHR::OPAQUE,
        CompositeAlpha::PreMultiplied => CompositeAlphaFlagsKHR::PRE_MULTIPLIED,
        CompositeAlpha::PostMultiplied => CompositeAlphaFlagsKHR::POST_MULTIPLIED,
        CompositeAlpha::Inherit => CompositeAlphaFlagsKHR::INHERIT,
    }
}
