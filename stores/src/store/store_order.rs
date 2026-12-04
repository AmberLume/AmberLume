use crate::resource::resource::Resource;
use std::sync::atomic::Ordering;
use utils::Duplicate;
use crate::ResourceId;

pub struct StoreOrder {
    pub key: u64,

    pub(crate) resource: Duplicate<Resource>,
}

impl StoreOrder {
    pub fn id(&self) -> ResourceId {
        self.resource.id
    }
    
    pub fn finish(self) {
        self.resource.loaded.store(true, Ordering::Release);
    }
}
