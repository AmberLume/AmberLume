use gpu::{ValidationFeatures, VulkanLayer};
use rhi::{BindlessLimits, RhiSettings, Validation};

pub fn rhi_settings(
    layers: &[VulkanLayer],
    validation_features: &[ValidationFeatures],
    frames_in_flight: u32,
    staging_size: u64,
) -> RhiSettings {
    let validation = Validation {
        api: layers.contains(&VulkanLayer::Validation),
        synchronization: validation_features.iter().any(|feature| matches!(feature, ValidationFeatures::Synchronization)),
        best_practices: validation_features.iter().any(|feature| matches!(feature, ValidationFeatures::BestPractices)),
        gpu_assisted: validation_features.iter().any(|feature| matches!(feature, ValidationFeatures::GpuAssisted)),
    };

    let bindless = BindlessLimits {
        samplers: 64,
        sampled_images: 4096,
        storage_images: 512,
    };

    RhiSettings {
        validation,
        frames_in_flight,
        staging_size,
        bindless,
    }
}
