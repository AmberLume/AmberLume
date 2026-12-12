use crate::pipeline::blend::blend_factor::BlendFactor;
use crate::pipeline::blend::blend_op::BlendOp;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BlendConfig {
    pub blend_op: BlendOp,
    pub src_blend: BlendFactor,
    pub dst_blend: BlendFactor,
}
