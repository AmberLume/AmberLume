use crate::direct_storage::direct_storage_error::DirectStorageError;
use crate::rhi::Rhi;
use utils::{Duplicate, Original};

pub trait AtomicWrites<R: Rhi>: Sized + Send + Sync {
    fn create(device: &Original<R::Device>) -> Result<Self, DirectStorageError>;

    fn write_buffer<D: AsRef<[u8]> + Send + 'static>(
        &self,
        data: D,
        destination: &Duplicate<R::Buffer>,
        offset: u64,
    );

    fn flush(&self, command_buffer: &mut R::CommandBuffer);

    fn destroy(self);
}
