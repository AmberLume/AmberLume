use crate::push_constants::push_constant_field::PushConstantField;
use std::collections::BTreeSet;

pub(crate) struct PushConstantsDescription {
    pub(crate) name: String,
    pub(crate) fields: Vec<PushConstantField>,
    pub(crate) stages: BTreeSet<String>,
}
