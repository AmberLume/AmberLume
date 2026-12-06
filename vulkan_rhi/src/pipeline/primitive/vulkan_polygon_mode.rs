use ash::vk;
use rhi::PolygonMode;

pub(crate) fn vulkan_polygon_mode(polygon_mode: PolygonMode) -> vk::PolygonMode {
    match polygon_mode {
        PolygonMode::Fill => vk::PolygonMode::FILL,
        PolygonMode::Line => vk::PolygonMode::LINE,
        PolygonMode::Point => vk::PolygonMode::POINT,
    }
}
