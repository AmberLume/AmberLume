use crate::push_constants::reflection_entry_point::ReflectionEntryPoint;
use crate::push_constants::reflection_parameter::ReflectionParameter;
use serde::Deserialize;

#[derive(Deserialize)]
pub(crate) struct Reflection {
    pub(crate) parameters: Vec<ReflectionParameter>,
    #[serde(rename = "entryPoints")]
    pub(crate) entry_points: Vec<ReflectionEntryPoint>,
}
