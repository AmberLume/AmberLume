use crate::image::clear_color::ClearColor;
use crate::pass::load_op::LoadOp;
use crate::pass::store_op::StoreOp;
use crate::rhi::Rhi;

pub struct ColorAttachment<'a, R: Rhi> {
    pub image: &'a R::Image,
    pub mip: u32,
    pub load: LoadOp<ClearColor>,
    pub store: StoreOp,
}
