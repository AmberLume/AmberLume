use crate::compute_pipeline::specialization_constant::SpecializationConstant;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComputePipelineDescription {
    pub label: String,

    pub code: &'static [u8],
    pub fn_name: String,
    pub specialization_constants: Vec<SpecializationConstant>,

    pub push_constants_size: u32,
}
