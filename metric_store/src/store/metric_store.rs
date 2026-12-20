use crate::node::metric_node::MetricNode;
use crate::snapshot::metric_snapshot::MetricSnapshot;
use crate::store::metric_scope::MetricScope;
use std::borrow::Cow;
use std::mem::take;

pub struct MetricStore {
    name: Cow<'static, str>,
    nodes: Vec<MetricNode>,
}

impl MetricStore {
    pub fn create(name: impl Into<Cow<'static, str>>) -> Self {
        Self {
            name: name.into(),
            nodes: Vec::new(),
        }
    }

    pub fn open_scope(&mut self) -> MetricScope<'_> {
        MetricScope::create(&mut self.nodes, self.name.clone())
    }

    pub fn take_snapshot(&mut self) -> MetricSnapshot {
        let nodes = take(&mut self.nodes);

        MetricSnapshot { nodes }
    }
}
