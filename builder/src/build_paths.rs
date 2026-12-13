use anyhow::Result;
use std::env::var;
use std::fs::create_dir_all;
use std::path::PathBuf;

#[derive(Debug)]
pub struct BuildPaths {
    pub root: PathBuf,
    pub defaults: PathBuf,
    pub prebuild: PathBuf,
    pub alpaca: PathBuf,
    pub cache: PathBuf,

    pub distribution: PathBuf,

    pub schema_descriptor: PathBuf,
}

impl BuildPaths {
    pub fn new() -> Result<Self> {
        let manifest_dir = PathBuf::from(var("CARGO_MANIFEST_DIR")?);
        let root = manifest_dir.parent().unwrap().to_path_buf();
        let defaults = manifest_dir.join("assets");

        let target = root.join("target");
        let generated = target.join("generated");

        let prebuild = generated.join("prebuild");
        let alpaca = generated.join("alpaca");
        let cache = generated.join(".builder_cache.bin");

        let distribution = target.join("distribution");

        let schema_descriptor = generated.join("amberlume_schema.json");

        create_dir_all(&generated)?;
        create_dir_all(&alpaca)?;
        create_dir_all(&distribution)?;

        let paths = Self {
            root,
            defaults,
            prebuild,
            alpaca,
            cache,

            distribution,

            schema_descriptor,
        };

        Ok(paths)
    }
}
