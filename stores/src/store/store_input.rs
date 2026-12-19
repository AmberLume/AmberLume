use bytes::Bytes;

pub enum StoreInput {
    Key { key: u64 },
    Bytes { bytes: Bytes },
}
