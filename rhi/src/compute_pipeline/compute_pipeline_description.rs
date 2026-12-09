#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComputePipelineDescription {
    pub label: String,

    pub code: &'static [u8],
    pub fn_name: String,

    pub push_constants_size: u32,
}
