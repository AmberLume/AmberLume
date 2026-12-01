use crate::pass::load_op::LoadOp;
use crate::pass::store_op::StoreOp;
use crate::rhi::Rhi;

pub trait Pass<R: Rhi>: Sized {
    fn begin(
        command_buffer: &mut R::CommandBuffer,
        image: &R::Image,
        load: LoadOp,
        store: StoreOp,
    ) -> Self;

    fn end(self, command_buffer: &mut R::CommandBuffer);
}
