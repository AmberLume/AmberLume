use crate::format::format_block::FormatBlock;
use rhi::Format;

pub(crate) fn vulkan_format_block(format: Format) -> FormatBlock {
    match format {
        Format::Bgra8UnormSrgb | Format::Rgba8UnormSrgb | Format::D32Float => FormatBlock {
            width: 1,
            height: 1,
            size: 4,
        },
    }
}
