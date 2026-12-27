use crate::buffer::vulkan_buffer::VulkanBuffer;
use crate::command::vulkan_command_buffer::VulkanCommandBuffer;
use crate::device::vulkan_device::VulkanDevice;
use crate::state::vulkan_buffer_state::VulkanBufferState;
use crate::timeline_scope::timeline_scope_error::timeline_scope_error;
use crate::timeline_scope::vulkan_timestamp_destination::VulkanTimestampDestination;
use crate::timeline_scope::vulkan_timestamp_stage::vulkan_timestamp_stage;
use crate::vulkan_rhi::VulkanRhi;
use ash::vk::{DeviceSize, QueryPool, QueryPoolCreateInfo, QueryResultFlags, QueryType};
use bytemuck::Pod;
use rhi::{TimelineScope, TimelineScopeError, TimestampField, TimestampStage};
use utils::{Duplicate, Original};

pub struct VulkanTimelineScope {
    device: Duplicate<VulkanDevice>,

    capacity: u32,

    handle: QueryPool,
    destinations: Vec<VulkanTimestampDestination>,
}

impl TimelineScope<VulkanRhi> for VulkanTimelineScope {
    fn create(
        device: &Original<VulkanDevice>,
        capacity: u32,
        label: &str,
    ) -> Result<Self, TimelineScopeError> {
        let create_info = QueryPoolCreateInfo::default()
            .query_type(QueryType::TIMESTAMP)
            .query_count(capacity);

        let handle = unsafe { device.handle.create_query_pool(&create_info, None) }.map_err(timeline_scope_error)?;

        device.name(handle, label);

        Ok(Self {
            device: device.duplicate("timeline scope"),

            capacity,

            handle,
            destinations: Vec::with_capacity(capacity as usize),
        })
    }

    fn reset(&mut self, command_buffer: &mut VulkanCommandBuffer) {
        unsafe {
            self.device
                .handle
                .cmd_reset_query_pool(command_buffer.handle, self.handle, 0, self.capacity)
        };

        self.destinations.clear();
    }

    fn write<T: Pod>(
        &mut self,
        command_buffer: &mut VulkanCommandBuffer,
        stage: TimestampStage,
        destination: &VulkanBuffer,
        destination_offset: u64,
        field: impl FnOnce(&T) -> &TimestampField,
    ) {
        let index = self.destinations.len() as u32;

        if index == self.capacity {
            panic!("Timeline scope is full: {} timestamps", self.capacity);
        }

        let offset = destination_offset + TimestampField::offset(field);

        self.device.resource_state_tracker.transition_buffer(
            command_buffer,
            destination,
            offset,
            size_of::<u64>() as DeviceSize,
            VulkanBufferState::COPY_DESTINATION,
        );

        unsafe {
            self.device.handle.cmd_write_timestamp2(
                command_buffer.handle,
                vulkan_timestamp_stage(stage),
                self.handle,
                index,
            )
        };

        self.destinations.push(VulkanTimestampDestination {
            buffer: destination.handle,
            offset,
        });
    }

    fn copy(&self, command_buffer: &mut VulkanCommandBuffer) {
        self.device.resource_state_tracker.flush(command_buffer);

        for (index, destination) in self.destinations.iter().enumerate() {
            unsafe {
                self.device.handle.cmd_copy_query_pool_results(
                    command_buffer.handle,
                    self.handle,
                    index as u32,
                    1,
                    destination.buffer,
                    destination.offset,
                    size_of::<u64>() as DeviceSize,
                    QueryResultFlags::TYPE_64 | QueryResultFlags::WAIT,
                )
            };
        }
    }

    fn free(&self) -> u32 {
        self.capacity - self.destinations.len() as u32
    }

    fn milliseconds(&self, timestamp: u64) -> f64 {
        timestamp as f64 * self.device.physical_device.timestamp_period as f64 / 1_000_000.0
    }

    fn destroy(self) {
        unsafe { self.device.handle.destroy_query_pool(self.handle, None) };
    }
}
