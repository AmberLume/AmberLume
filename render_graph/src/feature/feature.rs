use crate::context::context::Context;
use anyhow::Result;
use rhi::Rhi;

pub trait Feature<R: Rhi> {
    fn execute(&mut self, context: &mut Context<'_, R>) -> Result<()>;

    fn destroy(self: Box<Self>);
}
