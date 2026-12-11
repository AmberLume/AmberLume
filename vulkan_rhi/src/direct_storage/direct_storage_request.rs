use crate::buffer::staging_write::StagingWrite;
use crate::direct_storage::direct_storage_destination::DirectStorageDestination;

pub(crate) struct DirectStorageRequest {
    pub write: StagingWrite,
    pub size: u64,

    pub destination: DirectStorageDestination,

    pub sequence: u64,
}
