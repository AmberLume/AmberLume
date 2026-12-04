use crate::buffer::buffer_description::BufferDescription;
use crate::buffer::buffer_error::BufferError;
use crate::rhi::Rhi;
use utils::Original;

pub trait Buffer<R: Rhi>: Sized {
    fn create(
        device: &Original<R::Device>,
        description: BufferDescription,
        label: &str,
    ) -> Result<Self, BufferError>;

    fn write<T: Copy>(&self, offset: u64, data: &[T]);

    fn copy(
        &self,
        command_buffer: &mut R::CommandBuffer,
        destination: &R::Buffer,
        source_offset: u64,
        destination_offset: u64,
        size: u64,
    );

    fn size(&self) -> u64;

    fn destroy(self);
}
