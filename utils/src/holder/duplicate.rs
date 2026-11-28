use crate::holder::original_data::OriginalData;
use crate::holder::record::Record;
use std::ops::Deref;
use std::panic::Location;
use std::sync::Arc;
use std::sync::atomic::Ordering;

pub struct Duplicate<T> {
    id: u32,

    data: Arc<OriginalData<T>>,
}

impl<T> Duplicate<T> {
    #[track_caller]
    pub(crate) fn create(data: &Arc<OriginalData<T>>, label: &'static str) -> Self {
        let id = data.counter.fetch_add(1, Ordering::Relaxed);

        data.duplicates.insert(
            id,
            Record {
                label,
                location: Location::caller(),
            },
        );

        Self {
            id,

            data: data.clone(),
        }
    }

    #[track_caller]
    pub fn duplicate(&self, label: &'static str) -> Duplicate<T> {
        Duplicate::create(&self.data, label)
    }
}

impl<T> Deref for Duplicate<T> {
    type Target = T;

    fn deref(&self) -> &T {
        &self.data.value
    }
}

impl<T> Drop for Duplicate<T> {
    fn drop(&mut self) {
        self.data.duplicates.remove(&self.id);
    }
}
