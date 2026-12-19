use anyhow::Result;
use bytes::Bytes;
use stores::ResourceId;

pub trait ResourceBackend: Send + Sync + 'static {
    fn write(&self, id: ResourceId, bytes: Bytes) -> Result<()>;

    fn erase(&self, id: ResourceId);

    fn destroy(self);
}
