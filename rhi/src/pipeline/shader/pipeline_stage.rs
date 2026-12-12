use crate::pipeline::shader::shader_stage::ShaderStage;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PipelineStage {
    pub code: &'static [u8],
    pub fn_name: String,
    pub stage: ShaderStage,
}
