use crate::resource::resource_id::ResourceId;
use crate::resource::resource_state::ResourceState;
use crate::store::store_error::StoreError;
use std::sync::OnceLock;

pub struct Resource {
    pub id: ResourceId,

    pub(crate) state: OnceLock<ResourceState>,
}

impl Resource {
    pub fn is_loaded(&self) -> bool {
        matches!(self.state.get(), Some(ResourceState::Loaded))
    }

    pub fn wait(&self) -> Result<(), StoreError> {
        match self.state.wait() {
            ResourceState::Loaded => Ok(()),
            ResourceState::Failed => Err(StoreError::LoadFailed),
        }
    }
}
