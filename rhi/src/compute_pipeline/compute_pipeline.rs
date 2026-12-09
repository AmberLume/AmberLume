use crate::compute_pipeline::compute_pipeline_description::ComputePipelineDescription;
use crate::pipeline::pipeline_error::PipelineError;
use crate::rhi::Rhi;
use utils::Original;

pub trait ComputePipeline<R: Rhi>: Sized {
    fn create(
        device: &Original<R::Device>,
        description: ComputePipelineDescription,
    ) -> Result<Self, PipelineError>;

    fn destroy(self);
}
