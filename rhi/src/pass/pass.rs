use crate::pass::load_op::LoadOp;
use crate::pass::store_op::StoreOp;
use crate::rhi::Rhi;

pub trait Pass<Backend: Rhi>: Sized {
    fn begin(
        command_buffer: &mut Backend::CommandBuffer,
        image: &Backend::Image,
        load: LoadOp,
        store: StoreOp,
    ) -> Self;

    fn end(self, command_buffer: &mut Backend::CommandBuffer);
}
