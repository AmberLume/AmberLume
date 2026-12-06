use crate::pipeline::pipeline_description::PipelineDescription;
use crate::pipeline::pipeline_error::PipelineError;
use crate::rhi::Rhi;
use utils::Original;

pub trait Pipeline<R: Rhi>: Sized {
    fn create(
        device: &Original<R::Device>,
        description: PipelineDescription,
    ) -> Result<Self, PipelineError>;

    fn destroy(self);
}
