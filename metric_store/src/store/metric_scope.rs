use crate::node::metric_node::MetricNode;
use std::borrow::Cow;
use std::mem::take;

pub struct MetricScope<'parent> {
    parent: &'parent mut Vec<MetricNode>,
    name: Cow<'static, str>,
    children: Vec<MetricNode>,
}

impl<'parent> MetricScope<'parent> {
    pub(crate) fn create(parent: &'parent mut Vec<MetricNode>, name: Cow<'static, str>) -> Self {
        Self {
            parent,
            name,
            children: Vec::new(),
        }
    }

    pub fn push(&mut self, node: MetricNode) {
        self.children.push(node);
    }

    pub fn open_scope(&mut self, name: impl Into<Cow<'static, str>>) -> MetricScope<'_> {
        MetricScope::create(&mut self.children, name.into())
    }
}

impl Drop for MetricScope<'_> {
    fn drop(&mut self) {
        let name = take(&mut self.name);
        let children = take(&mut self.children);

        self.parent.push(MetricNode::Container { name, children });
    }
}
