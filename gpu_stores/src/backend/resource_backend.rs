use anyhow::Result;
use stores::ResourceId;

pub trait ResourceBackend: Send + Sync + 'static {
    fn write(&self, id: ResourceId, bytes: &[u8]) -> Result<()>;

    fn erase(&self, id: ResourceId);

    fn destroy(self);
}
