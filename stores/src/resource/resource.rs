use crate::resource::resource_id::ResourceId;
use std::sync::atomic::{AtomicBool, Ordering};

pub struct Resource {
    pub id: ResourceId,

    pub(crate) loaded: AtomicBool,
}

impl Resource {
    pub fn is_loaded(&self) -> bool {
        self.loaded.load(Ordering::Acquire)
    }
}
