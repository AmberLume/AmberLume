use explicit_rhi::{ExplicitRhiSettings, Validation};
use gpu::{ValidationFeatures, VulkanLayer};

pub fn explicit_rhi_settings(
    layers: &[VulkanLayer],
    validation_features: &[ValidationFeatures],
    frames_in_flight: u32,
) -> ExplicitRhiSettings {
    let validation = Validation {
        api: layers.contains(&VulkanLayer::Validation),
        synchronization: validation_features.iter().any(|feature| matches!(feature, ValidationFeatures::Synchronization)),
        best_practices: validation_features.iter().any(|feature| matches!(feature, ValidationFeatures::BestPractices)),
        gpu_assisted: validation_features.iter().any(|feature| matches!(feature, ValidationFeatures::GpuAssisted)),
    };

    ExplicitRhiSettings {
        validation,
        frames_in_flight,
    }
}
