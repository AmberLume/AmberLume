use serde::Deserialize;

#[derive(Deserialize)]
pub(crate) struct ReflectionEntryPointBinding {
    pub(crate) name: String,
}
