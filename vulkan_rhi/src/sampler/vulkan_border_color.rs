use ash::vk;
use rhi::BorderColor;

pub(crate) fn vulkan_border_color(border_color: BorderColor) -> vk::BorderColor {
    match border_color {
        BorderColor::TransparentBlack => vk::BorderColor::FLOAT_TRANSPARENT_BLACK,
        BorderColor::OpaqueBlack => vk::BorderColor::FLOAT_OPAQUE_BLACK,
        BorderColor::OpaqueWhite => vk::BorderColor::FLOAT_OPAQUE_WHITE,
    }
}
