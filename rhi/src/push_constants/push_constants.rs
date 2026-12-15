use crate::rhi::Rhi;

pub trait PushConstants<R: Rhi> {
    fn access(&self, command_buffer: &mut R::CommandBuffer);

    fn data(&self) -> impl AsRef<[u8]>;
}
