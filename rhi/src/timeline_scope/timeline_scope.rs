use crate::rhi::Rhi;
use crate::timeline_scope::timeline_scope_error::TimelineScopeError;
use crate::timeline_scope::timestamp_field::TimestampField;
use crate::timeline_scope::timestamp_stage::TimestampStage;
use bytemuck::Pod;
use utils::Original;

pub trait TimelineScope<R: Rhi>: Sized {
    fn create(
        device: &Original<R::Device>,
        capacity: u32,
        label: &str,
    ) -> Result<Self, TimelineScopeError>;

    fn reset(&mut self, command_buffer: &mut R::CommandBuffer);

    fn write<T: Pod>(
        &mut self,
        command_buffer: &mut R::CommandBuffer,
        stage: TimestampStage,
        destination: &R::Buffer,
        destination_offset: u64,
        field: impl FnOnce(&T) -> &TimestampField,
    );

    fn copy(&self, command_buffer: &mut R::CommandBuffer);

    fn free(&self) -> u32;

    fn milliseconds(&self, timestamp: u64) -> f64;

    fn destroy(self);
}
