use crate::instance::debug_messenger::DebugMessenger;
use crate::instance::instance_handle::InstanceHandle;
use crate::instance::rhi_error::rhi_error;
use crate::instance::validation_layer::ValidationLayer;
use ash::Entry;
use ash::ext::{debug_utils, metal_surface, swapchain_colorspace};
use ash::khr::{
    android_surface, portability_enumeration, surface, wayland_surface, win32_surface,
    xcb_surface, xlib_surface,
};
use ash::vk::ExtensionProperties;
use logger::info;
use rhi::{RhiError, RhiSettings};
use rollback::rollback;
use std::ffi::CStr;

pub(crate) struct VulkanInstance {
    pub entry: Entry,
    pub instance: InstanceHandle,
    pub surface_loader: surface::Instance,
    pub extensions: Vec<&'static CStr>,

    debug_messenger: Option<DebugMessenger>,

    pub frames_in_flight: u32,
}

impl VulkanInstance {
    const EXTENSIONS: [&'static CStr; 10] = [
        surface::NAME,
        wayland_surface::NAME,
        xlib_surface::NAME,
        xcb_surface::NAME,
        win32_surface::NAME,
        android_surface::NAME,
        metal_surface::NAME,
        swapchain_colorspace::NAME,
        debug_utils::NAME,
        portability_enumeration::NAME,
    ];

    #[rollback]
    pub fn create(settings: RhiSettings) -> Result<Self, RhiError> {
        if settings.frames_in_flight == 0 {
            return Err(RhiError::Unsupported(
                "zero frames in flight".into(),
            ));
        }

        let entry = Entry::linked();

        let available = unsafe { entry.enumerate_instance_extension_properties(None) }
            .map_err(rhi_error)?;
        let extensions = Self::EXTENSIONS
            .into_iter()
            .filter(|name| Self::is_available(&available, name))
            .collect::<Vec<&'static CStr>>();

        let validation_layer = ValidationLayer::create(&entry, settings.validation)?;

        let instance = rollback!(
            InstanceHandle::create(&entry, &extensions, validation_layer.as_ref())?,
            instance.destroy()
        );

        let validation_enabled = validation_layer.is_some();
        let validation_features = validation_layer
            .map(|layer| layer.features)
            .unwrap_or_default();

        let debug_messenger = if validation_enabled && extensions.contains(&debug_utils::NAME) {
            Some(DebugMessenger::create(&entry, &instance.handle)?)
        } else {
            None
        };

        info!(
            "VulkanInstance created: validation layer {}, features {:?}, debug messenger {}",
            validation_enabled,
            validation_features,
            debug_messenger.is_some(),
        );

        let surface_loader = surface::Instance::new(&entry, &instance.handle);

        Ok(Self {
            entry,
            instance,
            surface_loader,
            extensions,

            debug_messenger,

            frames_in_flight: settings.frames_in_flight,
        })
    }

    pub fn destroy(self) {
        if let Some(debug_messenger) = self.debug_messenger {
            debug_messenger.destroy();
        }

        self.instance.destroy();

        info!("VulkanInstance destroyed");
    }

    fn is_available(available: &[ExtensionProperties], name: &CStr) -> bool {
        available
            .iter()
            .any(|extension| extension.extension_name_as_c_str() == Ok(name))
    }
}
