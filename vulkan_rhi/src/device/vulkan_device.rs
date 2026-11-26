use crate::device::debug_utils::DebugUtils;
use crate::device::device_error::device_error;
use crate::device::vulkan_physical_device::VulkanPhysicalDevice;
use crate::queue::vulkan_queues::VulkanQueues;
use crate::state::vulkan_resource_state_tracker::VulkanResourceStateTracker;
use crate::vulkan_rhi::VulkanRhi;
use ash::ext::debug_utils;
use ash::khr::swapchain;
use ash::vk::{
    DeviceCreateInfo, DeviceQueueCreateInfo, Handle, PhysicalDeviceVulkan12Features,
    PhysicalDeviceVulkan13Features,
};
use explicit_rhi::{Device, DeviceError, PhysicalDevice, ResourceStateTracker};
use logger::info;
use std::ffi::c_char;

pub struct VulkanDevice {
    pub(crate) physical_device: VulkanPhysicalDevice,

    pub(crate) handle: ash::Device,
    pub(crate) swapchain_loader: swapchain::Device,
    debug_utils: Option<DebugUtils>,

    pub(crate) queues: VulkanQueues,
    pub(crate) resource_state_tracker: VulkanResourceStateTracker,
}

impl VulkanDevice {
    pub(crate) fn name<T: Handle>(&self, handle: T, name: &str) {
        if let Some(debug_utils) = &self.debug_utils {
            debug_utils.name(handle, name);
        }
    }
}

impl Device<VulkanRhi> for VulkanDevice {
    fn create(physical_device: &VulkanPhysicalDevice) -> Result<Self, DeviceError> {
        let priorities = [1.0f32];
        let queue_create_infos = physical_device
            .queue_families
            .unique()
            .into_iter()
            .map(|family| {
                DeviceQueueCreateInfo::default()
                    .queue_family_index(family)
                    .queue_priorities(&priorities)
            })
            .collect::<Vec<DeviceQueueCreateInfo>>();

        let extensions = VulkanPhysicalDevice::EXTENSIONS
            .iter()
            .map(|name| name.as_ptr())
            .collect::<Vec<*const c_char>>();

        let mut features_1_2 = PhysicalDeviceVulkan12Features::default().timeline_semaphore(true);
        let mut features_1_3 = PhysicalDeviceVulkan13Features::default()
            .dynamic_rendering(true)
            .synchronization2(true);

        let create_info = DeviceCreateInfo::default()
            .queue_create_infos(&queue_create_infos)
            .enabled_extension_names(&extensions)
            .push_next(&mut features_1_2)
            .push_next(&mut features_1_3);

        let handle = unsafe {
            physical_device
                .instance
                .instance
                .create_device(physical_device.handle, &create_info, None)
        }
        .map_err(device_error)?;

        let swapchain_loader = swapchain::Device::new(&physical_device.instance.instance, &handle);
        let debug_utils = physical_device
            .instance
            .extensions
            .contains(&debug_utils::NAME)
            .then(|| DebugUtils::create(physical_device, &handle));

        let queues = match VulkanQueues::create(&handle, debug_utils.as_ref(), physical_device) {
            Ok(queues) => queues,
            Err(error) => {
                unsafe { handle.destroy_device(None) };

                return Err(error);
            }
        };

        let resource_state_tracker = VulkanResourceStateTracker::create();

        info!("Device created: {}", physical_device.name());

        Ok(VulkanDevice {
            physical_device: physical_device.clone(),

            handle,
            swapchain_loader,
            debug_utils,

            queues,
            resource_state_tracker,
        })
    }

    fn resource_state_tracker(&self) -> &VulkanResourceStateTracker {
        &self.resource_state_tracker
    }

    fn destroy(self) -> Result<(), DeviceError> {
        let idle = unsafe { self.handle.device_wait_idle() }.map_err(device_error);

        self.queues.destroy(&self.handle);

        unsafe { self.handle.destroy_device(None) };

        info!("Device destroyed");

        idle
    }
}
