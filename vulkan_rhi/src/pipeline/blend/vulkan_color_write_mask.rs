use ash::vk::ColorComponentFlags;
use rhi::ColorWriteMask;

pub(crate) fn vulkan_color_write_mask(mask: ColorWriteMask) -> ColorComponentFlags {
    let mut flags = ColorComponentFlags::empty();

    if mask.red {
        flags |= ColorComponentFlags::R;
    }

    if mask.green {
        flags |= ColorComponentFlags::G;
    }

    if mask.blue {
        flags |= ColorComponentFlags::B;
    }

    if mask.alpha {
        flags |= ColorComponentFlags::A;
    }

    flags
}
