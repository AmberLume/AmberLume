use crate::push_constants::push_constant_kind::PushConstantKind;

pub(crate) struct PushConstantField {
    pub(crate) name: String,
    pub(crate) kind: PushConstantKind,
    pub(crate) offset: u64,
}
