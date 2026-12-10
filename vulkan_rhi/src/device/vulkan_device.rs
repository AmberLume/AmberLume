use crate::device::debug_utils::DebugUtils;
use crate::device::device_error::device_error;
use crate::device::vulkan_physical_device::VulkanPhysicalDevice;
use crate::queue::vulkan_queues::VulkanQueues;
use crate::state::vulkan_resource_state_tracker::VulkanResourceStateTracker;
use crate::vulkan_rhi::VulkanRhi;
use ash::ext::debug_utils;
use ash::khr::swapchain;
use ash::vk::{
    DeviceCreateInfo, DeviceQueueCreateInfo, Handle, PhysicalDeviceFeatures,
    PhysicalDeviceVulkan12Features, PhysicalDeviceVulkan13Features,
};
use gpu_allocator::vulkan::{Allocator, AllocatorCreateDesc};
use logger::info;
use parking_lot::Mutex;
use rhi::{Device, DeviceError, PhysicalDevice};
use utils::{Duplicate, Original, c_string_pointers};

pub struct VulkanDevice {
    pub(crate) physical_device: Duplicate<VulkanPhysicalDevice>,

    pub(crate) handle: ash::Device,
    pub(crate) swapchain_loader: swapchain::Device,
    pub(crate) debug_utils: Option<DebugUtils>,

    pub(crate) queues: VulkanQueues,
    pub(crate) allocator: Mutex<Allocator>,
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
    fn create(physical_device: &Original<VulkanPhysicalDevice>) -> Result<Self, DeviceError> {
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

        let extensions = c_string_pointers(physical_device.extensions.iter().copied());

        let features = PhysicalDeviceFeatures::default()
            .multi_draw_indirect(true)
            .draw_indirect_first_instance(true);
        let mut features_1_2 = PhysicalDeviceVulkan12Features::default()
            .timeline_semaphore(true)
            .buffer_device_address(true)
            .draw_indirect_count(physical_device.draw_indirect_count);
        let mut features_1_3 = PhysicalDeviceVulkan13Features::default()
            .dynamic_rendering(true)
            .synchronization2(true)
            .maintenance4(true);

        let create_info = DeviceCreateInfo::default()
            .queue_create_infos(&queue_create_infos)
            .enabled_extension_names(&extensions)
            .enabled_features(&features)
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

        let allocator = match Allocator::new(&AllocatorCreateDesc {
            instance: physical_device.instance.instance.clone(),
            device: handle.clone(),
            physical_device: physical_device.handle,
            debug_settings: Default::default(),
            buffer_device_address: true,
            allocation_sizes: Default::default(),
        }) {
            Ok(allocator) => allocator,
            Err(error) => {
                queues.destroy(&handle);

                unsafe { handle.destroy_device(None) };

                return Err(DeviceError::Unexpected(format!("{:?}", error)));
            }
        };

        let resource_state_tracker = VulkanResourceStateTracker::create();

        info!("Device created: {}", physical_device.name());

        Ok(VulkanDevice {
            physical_device: physical_device.duplicate("device"),

            handle,
            swapchain_loader,
            debug_utils,

            queues,
            allocator: Mutex::new(allocator),
            resource_state_tracker,
        })
    }

    fn destroy(self) -> Result<(), DeviceError> {
        let idle = unsafe { self.handle.device_wait_idle() }.map_err(device_error);

        drop(self.allocator);

        self.queues.destroy(&self.handle);

        unsafe { self.handle.destroy_device(None) };

        info!("Device destroyed");

        idle
    }
}
