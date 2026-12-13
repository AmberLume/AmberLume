use crate::bindless::bindless_error::BindlessError;
use crate::bindless::sampled_image_index::SampledImageIndex;
use crate::bindless::sampler_index::SamplerIndex;
use crate::bindless::storage_image_index::StorageImageIndex;
use crate::rhi::Rhi;
use utils::Original;

pub trait Bindless<R: Rhi>: Sized + Send + Sync {
    fn create(device: &Original<R::Device>) -> Result<Self, BindlessError>;

    fn bind_sampled(&self, image: &R::Image) -> Result<SampledImageIndex, BindlessError>;

    fn bind_sampled_mip(&self, image: &R::Image, mip: u32) -> Result<SampledImageIndex, BindlessError>;

    fn bind_storage(&self, image: &R::Image, mip: u32) -> Result<StorageImageIndex, BindlessError>;

    fn bind_sampler(&self, sampler: &R::Sampler) -> Result<SamplerIndex, BindlessError>;

    fn release_sampled(&self, index: SampledImageIndex);

    fn release_storage(&self, index: StorageImageIndex);

    fn release_sampler(&self, index: SamplerIndex);

    fn bind(&self, command_buffer: &mut R::CommandBuffer);

    fn destroy(self);
}
