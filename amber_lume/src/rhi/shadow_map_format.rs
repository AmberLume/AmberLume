use crate::limits::ShadowMapFormat;
use rhi::Format;

pub fn shadow_map_format(format: ShadowMapFormat) -> Format {
    match format {
        ShadowMapFormat::D16 => Format::D16Unorm,
        ShadowMapFormat::D32 => Format::D32Float,
    }
}
