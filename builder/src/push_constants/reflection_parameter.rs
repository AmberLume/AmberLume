use crate::push_constants::reflection_binding::ReflectionBinding;
use crate::push_constants::reflection_type::ReflectionType;
use serde::Deserialize;

#[derive(Deserialize)]
pub(crate) struct ReflectionParameter {
    pub(crate) name: String,
    pub(crate) binding: Option<ReflectionBinding>,
    #[serde(rename = "type")]
    pub(crate) parameter_type: ReflectionType,
}
