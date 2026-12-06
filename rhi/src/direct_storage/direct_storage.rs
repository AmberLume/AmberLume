use crate::direct_storage::direct_storage_error::DirectStorageError;
use crate::direct_storage::write_token::WriteToken;
use crate::rhi::Rhi;
use crate::settings::rhi_settings::RhiSettings;
use utils::{Duplicate, Original};

pub trait DirectStorage<R: Rhi>: Sized + Send + Sync {
    fn create(
        device: &Original<R::Device>,
        settings: RhiSettings,
    ) -> Result<Self, DirectStorageError>;

    fn write_buffer<T: Copy + 'static, D: AsRef<[T]> + Send + 'static>(
        &self,
        data: D,
        destination: &Duplicate<R::Buffer>,
        offset: u64,
    ) -> Result<WriteToken, DirectStorageError>;

    fn write_image<T: Copy + 'static, D: AsRef<[T]> + Send + 'static>(
        &self,
        data: D,
        destination: &Original<R::Image>,
        mip_level: u32,
    ) -> Result<WriteToken, DirectStorageError>;

    fn wait(&self, token: WriteToken) -> Result<(), DirectStorageError>;

    fn destroy(self) -> Result<(), DirectStorageError>;
}
