use crate::push_constants::reflection_entry_point_binding::ReflectionEntryPointBinding;
use serde::Deserialize;

#[derive(Deserialize)]
pub(crate) struct ReflectionEntryPoint {
    pub(crate) stage: String,
    #[serde(default)]
    pub(crate) bindings: Vec<ReflectionEntryPointBinding>,
}
