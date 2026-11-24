use crate::explicit_rhi::ExplicitRhi;
use crate::pass::load_op::LoadOp;
use crate::pass::pass_error::PassError;
use crate::pass::store_op::StoreOp;

pub trait Pass<Rhi: ExplicitRhi>: Sized {
    fn begin(
        command_buffer: &mut Rhi::CommandBuffer,
        image: &Rhi::Image,
        load: LoadOp,
        store: StoreOp,
    ) -> Result<Self, PassError>;

    fn end(self, command_buffer: &mut Rhi::CommandBuffer);
}
