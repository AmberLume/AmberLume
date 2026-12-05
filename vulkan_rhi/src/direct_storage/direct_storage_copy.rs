use crate::direct_storage::direct_storage_destination::DirectStorageDestination;

pub(crate) struct DirectStorageCopy {
    pub staging_offset: u64,
    pub size: u64,

    pub destination: DirectStorageDestination,
}
