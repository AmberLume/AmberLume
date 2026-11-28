use crate::instance::explicit_rhi_error::explicit_rhi_error;
use ash::Entry;
use ash::ext::validation_features;
use ash::vk::ValidationFeatureEnableEXT;
use explicit_rhi::{ExplicitRhiError, Validation};
use logger::warn;
use std::ffi::CStr;

pub(crate) struct ValidationLayer {
    pub features: Vec<ValidationFeatureEnableEXT>,
}

impl ValidationLayer {
    pub const NAME: &'static CStr = c"VK_LAYER_KHRONOS_validation";

    pub fn create(entry: &Entry, validation: Validation) -> Result<Option<Self>, ExplicitRhiError> {
        if !validation.is_enabled() {
            return Ok(None);
        }

        let layers = unsafe { entry.enumerate_instance_layer_properties() }.map_err(explicit_rhi_error)?;
        let available = layers.iter().any(|layer| layer.layer_name_as_c_str() == Ok(Self::NAME));

        if !available {
            warn!("Validation requested, but {:?} is not available", Self::NAME);

            return Ok(None);
        }

        let mut features = Vec::new();

        if validation.synchronization {
            features.push(ValidationFeatureEnableEXT::SYNCHRONIZATION_VALIDATION);
        }
        if validation.best_practices {
            features.push(ValidationFeatureEnableEXT::BEST_PRACTICES);
        }
        if validation.gpu_assisted {
            features.push(ValidationFeatureEnableEXT::GPU_ASSISTED);
        }

        if !features.is_empty() && !Self::supports_features(entry)? {
            warn!("Validation features requested, but {:?} does not support them", Self::NAME);

            features.clear();
        }

        Ok(Some(Self { features }))
    }

    fn supports_features(entry: &Entry) -> Result<bool, ExplicitRhiError> {
        let extensions = unsafe { entry.enumerate_instance_extension_properties(Some(Self::NAME)) }
            .map_err(explicit_rhi_error)?;

        Ok(extensions
            .iter()
            .any(|extension| extension.extension_name_as_c_str() == Ok(validation_features::NAME)))
    }
}
