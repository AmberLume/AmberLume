use crate::pass::load_op::LoadOp;
use crate::pass::store_op::StoreOp;
use crate::rhi::Rhi;

pub struct DepthAttachment<'a, R: Rhi> {
    pub layer: &'a R::ImageLayer,
    pub load: LoadOp<f32>,
    pub store: StoreOp,
}
