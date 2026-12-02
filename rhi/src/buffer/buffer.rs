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

    fn size(&self) -> u64;

    fn destroy(self);
}
