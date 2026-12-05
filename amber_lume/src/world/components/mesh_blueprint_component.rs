use resources::ResourceKey;
use shipyard::Component;

#[derive(Component)]
pub struct MeshBlueprintComponent {
    pub resource_key: ResourceKey,
}

impl MeshBlueprintComponent {
    pub fn new(resource_key: ResourceKey) -> Self {
        Self {
            resource_key,
        }
    }
}
