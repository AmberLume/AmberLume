use crate::bindless::bindless_layout_handle::BindlessLayoutHandle;
use crate::device::debug_utils::DebugUtils;
use crate::device::device_error::device_error;
use crate::device::vulkan_physical_device::VulkanPhysicalDevice;
use crate::pipeline::pipeline_layout_handle::PipelineLayoutHandle;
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
use rhi::{BindlessLimits, Device, DeviceError, PhysicalDevice, RhiSettings};
use rollback::rollback;
use utils::{Duplicate, Original, c_string_pointers};

pub struct VulkanDevice {
    pub(crate) physical_device: Duplicate<VulkanPhysicalDevice>,

    pub(crate) handle: ash::Device,
    pub(crate) swapchain_loader: swapchain::Device,
    pub(crate) debug_utils: Option<DebugUtils>,

    pub(crate) queues: VulkanQueues,
    pub(crate) allocator: Mutex<Allocator>,
    pub(crate) resource_state_tracker: VulkanResourceStateTracker,

    pub(crate) bindless_limits: BindlessLimits,
    pub(crate) bindless_layout: BindlessLayoutHandle,
    pub(crate) pipeline_layout: PipelineLayoutHandle,
}

impl VulkanDevice {
    pub(crate) fn name<T: Handle>(&self, handle: T, name: &str) {
        if let Some(debug_utils) = &self.debug_utils {
            debug_utils.name(handle, name);
        }
    }
}

impl Device<VulkanRhi> for VulkanDevice {
    #[rollback]
    fn create(
        physical_device: &Original<VulkanPhysicalDevice>, 
        settings: RhiSettings,
    ) -> Result<Self, DeviceError> {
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
            .draw_indirect_first_instance(true)
            .sampler_anisotropy(true)
            .texture_compression_bc(physical_device.texture_compression_bc)
            .texture_compression_astc_ldr(physical_device.texture_compression_astc_ldr)
            .shader_storage_image_extended_formats(true)
            .shader_sampled_image_array_dynamic_indexing(true)
            .shader_storage_image_array_dynamic_indexing(true);
        let mut features_1_2 = PhysicalDeviceVulkan12Features::default()
            .timeline_semaphore(true)
            .buffer_device_address(true)
            .draw_indirect_count(physical_device.draw_indirect_count)
            .runtime_descriptor_array(true)
            .descriptor_binding_partially_bound(true)
            .descriptor_binding_sampled_image_update_after_bind(true)
            .descriptor_binding_storage_image_update_after_bind(true)
            .descriptor_binding_update_unused_while_pending(true)
            .shader_sampled_image_array_non_uniform_indexing(true)
            .shader_storage_image_array_non_uniform_indexing(true);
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

        let handle = rollback!(
            unsafe {
                physical_device
                    .instance
                    .instance
                    .handle
                    .create_device(physical_device.handle, &create_info, None)
            }
            .map_err(device_error)?,
            unsafe { handle.destroy_device(None) }
        );

        let swapchain_loader = swapchain::Device::new(&physical_device.instance.instance.handle, &handle);
        let debug_utils = physical_device
            .instance
            .extensions
            .contains(&debug_utils::NAME)
            .then(|| DebugUtils::create(physical_device, &handle));

        let queues = rollback!(
            VulkanQueues::create(&handle, debug_utils.as_ref(), physical_device)?,
            queues.destroy(&handle)
        );

        let allocator = rollback!(
            Allocator::new(&AllocatorCreateDesc {
                instance: physical_device.instance.instance.handle.clone(),
                device: handle.clone(),
                physical_device: physical_device.handle,
                debug_settings: Default::default(),
                buffer_device_address: true,
                allocation_sizes: Default::default(),
            })
            .map_err(|error| DeviceError::Unexpected(format!("{:?}", error)))?,
            drop(allocator)
        );

        let bindless_layout = rollback!(
            BindlessLayoutHandle::create(&handle, settings.bindless).map_err(device_error)?,
            bindless_layout.destroy(&handle)
        );

        let pipeline_layout = rollback!(
            PipelineLayoutHandle::create(&handle, &bindless_layout).map_err(device_error)?,
            pipeline_layout.destroy(&handle)
        );

        if let Some(debug_utils) = &debug_utils {
            debug_utils.name(bindless_layout.handle, "bindless layout");
            debug_utils.name(pipeline_layout.handle, "pipeline layout");
        }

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

            bindless_limits: settings.bindless,
            bindless_layout,
            pipeline_layout,
        })
    }

    fn destroy(self) -> Result<(), DeviceError> {
        let idle = unsafe { self.handle.device_wait_idle() }.map_err(device_error);

        self.pipeline_layout.destroy(&self.handle);
        self.bindless_layout.destroy(&self.handle);

        drop(self.allocator);

        self.queues.destroy(&self.handle);

        unsafe { self.handle.destroy_device(None) };

        info!("Device destroyed");

        idle
    }
}
