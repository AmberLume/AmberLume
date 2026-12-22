use crate::context::feature_context::FeatureContext;
use anyhow::Result;
use rhi::Rhi;

pub trait Feature<R: Rhi, S> {
    fn name(&self) -> &'static str;

    fn execute(&mut self, context: &mut FeatureContext<'_, R, S>) -> Result<()>;

    fn destroy(self: Box<Self>);
}
