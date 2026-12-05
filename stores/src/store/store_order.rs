use crate::resource::resource::Resource;
use crate::resource::resource_state::ResourceState;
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
        let _ = self.resource.state.set(ResourceState::Loaded);
    }
}

impl Drop for StoreOrder {
    fn drop(&mut self) {
        let _ = self.resource.state.set(ResourceState::Failed);
    }
}
