use resource_residency::ResRef;
use shipyard::Component;
use std::sync::Arc;
use stores::Resource;
use utils::Duplicate;

#[derive(Component)]
pub struct MeshComponent {
    pub handle: Arc<ResRef>,
    pub resource: Option<Duplicate<Resource>>,
}
