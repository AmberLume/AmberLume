use serde::Deserialize;

#[derive(Deserialize)]
pub(crate) struct ReflectionBinding {
    pub(crate) kind: String,
    #[serde(default)]
    pub(crate) offset: u64,
}
