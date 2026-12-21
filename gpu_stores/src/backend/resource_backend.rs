use anyhow::Result;
use bytes::Bytes;
use metric_store::MetricScope;
use stores::ResourceId;

pub trait ResourceBackend: Send + Sync + 'static {
    fn write(&self, id: ResourceId, bytes: Bytes) -> Result<()>;

    fn erase(&self, id: ResourceId);

    fn write_metrics(&self, metric_scope: &mut MetricScope<'_>);

    fn destroy(self);
}
