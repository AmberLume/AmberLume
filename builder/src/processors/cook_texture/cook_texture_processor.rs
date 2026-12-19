use std::fs::{create_dir_all, read, write};
use std::path::PathBuf;
use std::sync::Arc;
use anyhow::Result;
use asset_codec::TextureData;
use dashmap::DashMap;
use parking_lot::Mutex;
use resource_data::texture_layout::TextureLayout;
use tracing::info;
use crate::build_paths::BuildPaths;
use crate::build_task::CookTextureTask;
use crate::cache::Cache;
use crate::dispatcher::Dispatcher;
use crate::platform::Platform;
use crate::processors::processor::Processor;

pub struct CookTextureProcessor {
    cache: Arc<Cache>,

    paths: BuildPaths,

    cooks: DashMap<PathBuf, Arc<Mutex<()>>>,
}

impl CookTextureProcessor {
    pub fn create(
        cache: Arc<Cache>,
        paths: BuildPaths,
    ) -> Self {
        Self {
            cache,

            paths,

            cooks: DashMap::new(),
        }
    }
}

impl Processor<CookTextureTask> for CookTextureProcessor {
    fn process(&self, _dispatcher: Arc<Dispatcher>, task: &CookTextureTask) -> Result<()> {
        let origin_key = task.build_target.entry.to_string_lossy().into_owned();

        let cook = self.cooks.entry(task.resource_path.clone()).or_default().clone();
        let _cooking = cook.lock();

        let ktx2 = read(&task.source)?;

        for platform in Platform::ALL {
            let target_path = self.paths.platform_texture(&platform, &task.resource_path);

            if !target_path.exists() {
                info!("Cooking {} texture: {:?}", platform.name, target_path);

                let texture = TextureData::decode(&ktx2, platform.block_format)?;

                let format = if texture.is_srgb {
                    platform.srgb_format
                } else {
                    platform.linear_format
                };

                if let Some(parent) = target_path.parent() {
                    create_dir_all(parent)?;
                }

                let mips = texture.levels.iter().map(Vec::as_slice).collect::<Vec<_>>();
                let texture_layout = TextureLayout::pack(texture.width, texture.height, format, &mips);

                write(&target_path, texture_layout.to_bytes())?;
            } else {
                info!("Cached {} texture {:?}", platform.name, target_path);
            }

            self.cache.record_output(&origin_key, target_path.to_string_lossy().into_owned());
        }

        Ok(())
    }
}
