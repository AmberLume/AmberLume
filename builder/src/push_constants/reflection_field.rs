use crate::push_constants::reflection_binding::ReflectionBinding;
use crate::push_constants::reflection_type::ReflectionType;
use serde::Deserialize;

#[derive(Deserialize)]
pub(crate) struct ReflectionField {
    pub(crate) name: String,
    #[serde(rename = "type")]
    pub(crate) field_type: ReflectionType,
    pub(crate) binding: Option<ReflectionBinding>,
}
