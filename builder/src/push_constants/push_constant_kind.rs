#[derive(Debug, PartialEq)]
pub(crate) enum PushConstantKind {
    ReadBuffer,
    ReadWriteBuffer,
    U32,
}
