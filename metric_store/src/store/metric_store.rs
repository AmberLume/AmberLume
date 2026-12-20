use crate::node::metric_node::MetricNode;
use crate::snapshot::metric_snapshot::MetricSnapshot;
use crate::store::metric_scope::MetricScope;
use std::borrow::Cow;
use std::mem::take;

pub struct MetricStore {
    nodes: Vec<MetricNode>,
}

impl MetricStore {
    pub fn create() -> Self {
        Self { nodes: Vec::new() }
    }

    pub fn push(&mut self, node: MetricNode) {
        self.nodes.push(node);
    }

    pub fn open_scope(&mut self, name: impl Into<Cow<'static, str>>) -> MetricScope<'_> {
        MetricScope::create(&mut self.nodes, name.into())
    }

    pub fn take_snapshot(&mut self) -> MetricSnapshot {
        let nodes = take(&mut self.nodes);

        MetricSnapshot { nodes }
    }
}
