#[derive(Debug)]
pub(crate) enum PushConstantKind {
    ReadBuffer,
    ReadWriteBuffer,
    U32,
}
