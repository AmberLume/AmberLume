use crate::push_constants::reflection_field::ReflectionField;
use serde::Deserialize;

#[derive(Deserialize)]
pub(crate) struct ReflectionType {
    pub(crate) kind: String,
    pub(crate) name: Option<String>,
    #[serde(rename = "scalarType")]
    pub(crate) scalar_type: Option<String>,
    #[serde(rename = "elementType")]
    pub(crate) element_type: Option<Box<ReflectionType>>,
    #[serde(default)]
    pub(crate) fields: Vec<ReflectionField>,
}
