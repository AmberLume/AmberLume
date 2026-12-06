use crate::format::format::Format;
use crate::pipeline::blend::blend_config::BlendConfig;
use crate::pipeline::blend::color_write_mask::ColorWriteMask;
use crate::pipeline::depth::compare_op::CompareOp;
use crate::pipeline::multisample::sample_count::SampleCount;
use crate::pipeline::primitive::cull_mode::CullMode;
use crate::pipeline::primitive::front_face::FrontFace;
use crate::pipeline::primitive::polygon_mode::PolygonMode;
use crate::pipeline::primitive::primitive_topology::PrimitiveTopology;
use crate::pipeline::shader::pipeline_stage::PipelineStage;

#[derive(Clone, Debug, PartialEq)]
pub struct PipelineDescription {
    pub label: String,

    pub stages: Vec<PipelineStage>,

    pub color_formats: Vec<Format>,
    pub depth_format: Option<Format>,
    pub view_mask: u32,

    pub cull_mode: CullMode,
    pub polygon_mode: PolygonMode,
    pub front_face: FrontFace,
    pub primitive_topology: PrimitiveTopology,

    pub depth_bias_enable: bool,
    pub depth_bias_constant_factor: f32,
    pub depth_bias_slope_factor: f32,

    pub depth_test: bool,
    pub depth_write: bool,
    pub depth_compare_op: CompareOp,

    pub msaa_samples: SampleCount,

    pub blend_enabled: bool,
    pub color_blend: Option<BlendConfig>,
    pub alpha_blend: Option<BlendConfig>,
    pub color_write_mask: ColorWriteMask,

    pub push_constants_size: u32,
}
