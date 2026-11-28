use crate::holder::duplicate::Duplicate;
use crate::holder::original_data::OriginalData;
use dashmap::DashMap;
use ptr::read;
use std::any::type_name;
use std::mem::ManuallyDrop;
use std::ops::Deref;
use std::ptr;
use std::sync::Arc;
use std::sync::atomic::AtomicU32;
use std::thread;

pub struct Original<T> {
    data: Arc<OriginalData<T>>,
}

impl<T> Original<T> {
    #[track_caller]
    pub fn create(value: T) -> Self {
        Self {
            data: Arc::new(OriginalData {
                value,
                duplicates: DashMap::new(),
                counter: AtomicU32::new(0),
            }),
        }
    }

    #[track_caller]
    pub fn duplicate(&self, label: &'static str) -> Duplicate<T> {
        Duplicate::create(&self.data, label)
    }

    pub fn duplicate_count(&self) -> usize {
        Arc::strong_count(&self.data) - 1
    }

    pub fn unwrap(self) -> T {
        let holder = ManuallyDrop::new(self);
        let data = unsafe { read(&holder.data) };

        match Arc::try_unwrap(data) {
            Ok(data) => data.value,
            Err(_) => panic!("Unwrap of a duplicated original: {}", holder.report()),
        }
    }

    fn report(&self) -> String {
        let mut report = format!(
            "Original<{}> has {} duplicates",
            type_name::<T>(),
            self.data.duplicates.len(),
        );

        for duplicate in self.data.duplicates.iter() {
            report.push_str(&format!("\n  {} at {}", duplicate.label, duplicate.location));
        }

        report
    }
}

impl<T> Deref for Original<T> {
    type Target = T;

    fn deref(&self) -> &T {
        &self.data.value
    }
}

impl<T> Drop for Original<T> {
    fn drop(&mut self) {
        if !thread::panicking() {
            panic!("Original dropped without unwrap: {}", self.report());
        }
    }
}
