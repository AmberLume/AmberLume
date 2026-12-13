use crate::direct_storage::direct_storage_destination::DirectStorageDestination;

pub(crate) struct DirectStorageRequest {
    pub data: Box<dyn AsRef<[u8]> + Send>,

    pub destination: DirectStorageDestination,

    pub sequence: u64,
}
