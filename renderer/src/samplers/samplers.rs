use rhi::{
    AddressMode, Bindless, BorderColor, CompareOp, Filter, MipmapMode, Rhi, Sampler, SamplerDescription, SamplerError,
    SamplerIndex,
};
use rollback::rollback;
use utils::Original;

pub(crate) struct Samplers<R: Rhi> {
    linear_clamp: R::Sampler,
    shadow: R::Sampler,
}

impl<R: Rhi> Samplers<R> {
    #[rollback]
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

        let linear_clamp = rollback!(
            R::Sampler::create(device, description, "linear clamp")?,
            linear_clamp.destroy()
        );

        let shadow_description = SamplerDescription {
            mag_filter: Filter::Linear,
            min_filter: Filter::Linear,
            mipmap_mode: MipmapMode::Linear,

            address_mode_u: AddressMode::ClampToBorder,
            address_mode_v: AddressMode::ClampToBorder,
            address_mode_w: AddressMode::ClampToBorder,

            mip_lod_bias: 0.0,
            min_lod: 0.0,
            max_lod: 0.0,

            max_anisotropy: None,
            compare_op: Some(CompareOp::Less),
            border_color: BorderColor::OpaqueWhite,
        };

        let shadow = R::Sampler::create(device, shadow_description, "shadow")?;

        let samplers = Self { linear_clamp, shadow };

        bindless.bind_sampler(&samplers.linear_clamp, samplers.linear_clamp());
        bindless.bind_sampler(&samplers.shadow, samplers.shadow());

        Ok(samplers)
    }

    pub fn linear_clamp(&self) -> SamplerIndex {
        SamplerIndex { index: 0 }
    }

    pub fn shadow(&self) -> SamplerIndex {
        SamplerIndex { index: 1 }
    }

    pub fn destroy(self) {
        self.shadow.destroy();
        self.linear_clamp.destroy();
    }
}
