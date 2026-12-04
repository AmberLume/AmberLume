use crate::direct_storage::direct_storage_error::DirectStorageError;
use crate::direct_storage::write_token::WriteToken;
use crate::rhi::Rhi;
use crate::settings::rhi_settings::RhiSettings;
use utils::Original;

pub trait DirectStorage<R: Rhi>: Sized {
    fn create(
        device: &Original<R::Device>,
        settings: RhiSettings,
    ) -> Result<Self, DirectStorageError>;

    fn write<T: Copy + 'static, D: AsRef<[T]> + Send + 'static>(
        &self,
        destination: &Original<R::Buffer>,
        offset: u64,
        data: D,
    ) -> Result<WriteToken, DirectStorageError>;

    fn wait(&self, token: WriteToken) -> Result<(), DirectStorageError>;

    fn destroy(self) -> Result<(), DirectStorageError>;
}
