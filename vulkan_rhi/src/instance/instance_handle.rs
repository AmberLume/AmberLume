use crate::instance::rhi_error::rhi_error;
use crate::instance::validation_layer::ValidationLayer;
use ash::khr::portability_enumeration;
use ash::vk::{
    API_VERSION_1_3, ApplicationInfo, InstanceCreateFlags, InstanceCreateInfo,
    ValidationFeaturesEXT, make_api_version,
};
use ash::{Entry, Instance};
use rhi::RhiError;
use std::ffi::CStr;
use utils::c_string_pointers;

pub struct InstanceHandle {
    pub(crate) handle: Instance,
}

impl InstanceHandle {
    pub(crate) fn create(
        entry: &Entry,
        extensions: &[&'static CStr],
        validation_layer: Option<&ValidationLayer>,
    ) -> Result<Self, RhiError> {
        let extension_names = c_string_pointers(extensions.iter().copied());
        let layers = c_string_pointers(validation_layer.iter().map(|_| ValidationLayer::NAME));

        let application_info = ApplicationInfo::default()
            .application_name(c"Lume")
            .application_version(make_api_version(0, 0, 1, 0))
            .engine_name(c"AmberLume")
            .engine_version(make_api_version(0, 0, 1, 0))
            .api_version(API_VERSION_1_3);

        let mut validation_features = ValidationFeaturesEXT::default();

        let mut create_info = InstanceCreateInfo::default()
            .application_info(&application_info)
            .enabled_extension_names(&extension_names)
            .enabled_layer_names(&layers);

        if extensions.contains(&portability_enumeration::NAME) {
            create_info = create_info.flags(InstanceCreateFlags::ENUMERATE_PORTABILITY_KHR);
        }

        if let Some(validation_layer) = validation_layer && !validation_layer.features.is_empty() {
            validation_features = validation_features.enabled_validation_features(&validation_layer.features);
            create_info = create_info.push_next(&mut validation_features);
        }

        let handle = unsafe { entry.create_instance(&create_info, None) }.map_err(rhi_error)?;

        Ok(Self { handle })
    }

    pub(crate) fn destroy(self) {
        unsafe { self.handle.destroy_instance(None) };
    }
}
