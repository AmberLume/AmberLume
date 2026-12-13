use crate::rhi::Rhi;
use crate::sampler::sampler_description::SamplerDescription;
use crate::sampler::sampler_error::SamplerError;
use utils::Original;

pub trait Sampler<R: Rhi>: Sized + Send + Sync {
    fn create(
        device: &Original<R::Device>,
        description: SamplerDescription,
        label: &str,
    ) -> Result<Self, SamplerError>;

    fn destroy(self);
}
