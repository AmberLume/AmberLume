use crate::holder::record::Record;
use dashmap::DashMap;
use std::sync::atomic::AtomicU32;

pub(crate) struct OriginalData<T> {
    pub(crate) value: T,
    pub(crate) duplicates: DashMap<u32, Record>,
    pub(crate) counter: AtomicU32,
}
