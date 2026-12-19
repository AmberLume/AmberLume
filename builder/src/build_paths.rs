use crate::platform::Platform;
use anyhow::Result;
use asset_codec::BlockFormat;
use std::env::var;
use std::fs::create_dir_all;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug)]
pub struct BuildPaths {
    pub root: PathBuf,
    pub defaults: PathBuf,
    pub generated: PathBuf,
    pub prebuild: PathBuf,
    pub alpaca: PathBuf,
    pub intermediate: PathBuf,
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
        let intermediate = generated.join("intermediate");
        let cache = generated.join(".builder_cache.bin");

        let distribution = target.join("distribution");

        let schema_descriptor = generated.join("amberlume_schema.json");

        create_dir_all(&generated)?;
        create_dir_all(&alpaca)?;
        create_dir_all(&intermediate)?;
        create_dir_all(&distribution)?;

        let paths = Self {
            root,
            defaults,
            generated,
            prebuild,
            alpaca,
            intermediate,
            cache,

            distribution,

            schema_descriptor,
        };

        Ok(paths)
    }

    pub fn intermediate_texture(&self, resource_path: &Path) -> PathBuf {
        self.intermediate.join(resource_path).with_extension("ktx2")
    }

    pub fn intermediate_reflection(&self, resource_path: &Path) -> PathBuf {
        self.intermediate.join(resource_path).with_extension("json")
    }

    pub fn platform_textures(&self, platform: &Platform) -> PathBuf {
        let folder = match platform.block_format {
            BlockFormat::Bc7 => "bc7",
            BlockFormat::Astc4x4 => "astc",
        };

        self.intermediate.join(folder)
    }

    pub fn platform_texture(&self, platform: &Platform, resource_path: &Path) -> PathBuf {
        self.platform_textures(platform).join(resource_path)
    }

    pub fn platform_assets(&self, platform: &Platform) -> PathBuf {
        self.distribution.join(platform.name).join("assets")
    }
}
