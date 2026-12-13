use crate::pipeline::depth::compare_op::CompareOp;
use crate::sampler::address_mode::AddressMode;
use crate::sampler::border_color::BorderColor;
use crate::sampler::filter::Filter;
use crate::sampler::mipmap_mode::MipmapMode;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SamplerDescription {
    pub mag_filter: Filter,
    pub min_filter: Filter,
    pub mipmap_mode: MipmapMode,

    pub address_mode_u: AddressMode,
    pub address_mode_v: AddressMode,
    pub address_mode_w: AddressMode,

    pub mip_lod_bias: f32,
    pub min_lod: f32,
    pub max_lod: f32,

    pub max_anisotropy: Option<f32>,
    pub compare_op: Option<CompareOp>,
    pub border_color: BorderColor,
}
