use crate::format::format_block::FormatBlock;
use rhi::Format;

pub(crate) fn vulkan_format_block(format: Format) -> FormatBlock {
    match format {
        Format::Bgra8UnormSrgb | Format::Rgba8UnormSrgb | Format::D32Float => FormatBlock {
            width: 1,
            height: 1,
            size: 4,
        },
        Format::R8Unorm => FormatBlock {
            width: 1,
            height: 1,
            size: 1,
        },
        Format::R16Float => FormatBlock {
            width: 1,
            height: 1,
            size: 2,
        },
        Format::Rgba16Float => FormatBlock {
            width: 1,
            height: 1,
            size: 8,
        },
        Format::D16Unorm => FormatBlock {
            width: 1,
            height: 1,
            size: 2,
        },
        Format::Bc7Unorm | Format::Bc7Srgb | Format::Astc4x4Unorm | Format::Astc4x4Srgb => {
            FormatBlock {
                width: 4,
                height: 4,
                size: 16,
            }
        }
    }
}
