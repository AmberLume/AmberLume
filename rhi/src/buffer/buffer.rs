use crate::buffer::buffer_access::BufferAccess;
use crate::buffer::buffer_description::BufferDescription;
use crate::buffer::buffer_error::BufferError;
use crate::rhi::Rhi;
use std::ops::Range;
use utils::Original;

pub trait Buffer<R: Rhi>: Sized + Send + Sync {
    fn create(
        device: &Original<R::Device>,
        description: BufferDescription,
        label: &str,
    ) -> Result<Self, BufferError>;

    fn write(&self, offset: u64, data: &[u8]);

    fn read(&self, offset: u64, size: u64) -> &[u8];

    fn copy(
        &self,
        command_buffer: &mut R::CommandBuffer,
        source_offset: u64,
        size: u64,
        destination: &R::Buffer,
        destination_offset: u64,
    );

    fn copy_to_image(
        &self,
        command_buffer: &mut R::CommandBuffer,
        source_offset: u64,
        destination: &R::Image,
        mip_level: u32,
        rows: Range<u32>,
    );

    fn fill(&self, command_buffer: &mut R::CommandBuffer, offset: u64, size: u64, value: u32);

    fn access(&self, command_buffer: &mut R::CommandBuffer, offset: u64, size: u64, access: BufferAccess);

    fn size(&self) -> u64;

    fn address(&self) -> u64;

    fn destroy(self);
}
