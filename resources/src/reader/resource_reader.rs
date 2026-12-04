use anyhow::Result;

pub trait ResourceReader: Send + Sync {
    fn get_resource(&self, name: &str) -> Result<&[u8]>;

    fn get_resource_by_key(&self, key: u64) -> Result<&[u8]>;
}
