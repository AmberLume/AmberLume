use rhi::{
    AddressMode, Bindless, BorderColor, Filter, MipmapMode, Rhi, Sampler, SamplerDescription, SamplerError,
    SamplerIndex,
};
use utils::Original;

pub(crate) struct Samplers<R: Rhi> {
    linear_clamp: R::Sampler,
}

impl<R: Rhi> Samplers<R> {
    pub fn create(device: &Original<R::Device>, bindless: &R::Bindless, anisotropy: f32) -> Result<Self, SamplerError> {
        let description = SamplerDescription {
            mag_filter: Filter::Linear,
            min_filter: Filter::Linear,
            mipmap_mode: MipmapMode::Linear,

            address_mode_u: AddressMode::ClampToEdge,
            address_mode_v: AddressMode::ClampToEdge,
            address_mode_w: AddressMode::ClampToEdge,

            mip_lod_bias: 0.0,
            min_lod: 0.0,
            max_lod: 12.0,

            max_anisotropy: Some(anisotropy),
            compare_op: None,
            border_color: BorderColor::OpaqueBlack,
        };

        let linear_clamp = R::Sampler::create(device, description, "linear clamp")?;

        let samplers = Self { linear_clamp };

        bindless.bind_sampler(&samplers.linear_clamp, samplers.linear_clamp());

        Ok(samplers)
    }

    pub fn linear_clamp(&self) -> SamplerIndex {
        SamplerIndex { index: 0 }
    }

    pub fn destroy(self) {
        self.linear_clamp.destroy();
    }
}
