use anyhow::Result;
use resource_data::resource_key::ResourceKey;

pub trait ResourceReader: Send + Sync {
    fn get_resource(&self, key: ResourceKey) -> Result<&'static [u8]>;
}
