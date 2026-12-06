use ash::vk::SampleCountFlags;
use rhi::SampleCount;

pub(crate) fn vulkan_sample_count(sample_count: SampleCount) -> SampleCountFlags {
    match sample_count {
        SampleCount::One => SampleCountFlags::TYPE_1,
        SampleCount::Two => SampleCountFlags::TYPE_2,
        SampleCount::Four => SampleCountFlags::TYPE_4,
        SampleCount::Eight => SampleCountFlags::TYPE_8,
        SampleCount::Sixteen => SampleCountFlags::TYPE_16,
    }
}
