use std::fs::{create_dir_all, read, write};
use std::path::PathBuf;
use std::sync::Arc;
use anyhow::Result;
use asset_codec::TextureData;
use bytemuck::{bytes_of, cast_slice};
use dashmap::DashMap;
use parking_lot::Mutex;
use resource_data::mip_layout::MipLayout;
use resource_data::texture_format::TextureFormat;
use resource_data::texture_layout::TextureLayout;
use tracing::info;
use crate::build_paths::BuildPaths;
use crate::build_task::CookTextureTask;
use crate::cache::Cache;
use crate::dispatcher::Dispatcher;
use crate::platform::Platform;
use crate::processors::processor::Processor;

const BLOCK_SIZE: usize = 16;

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
            let target_path = self.paths.cooked_texture(&platform, &task.resource_path);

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

                write(&target_path, texture_blob(&texture, format))?;
            } else {
                info!("Cached {} texture {:?}", platform.name, target_path);
            }

            self.cache.record_output(&origin_key, target_path.to_string_lossy().into_owned());
        }

        Ok(())
    }
}

fn texture_blob(texture: &TextureData, format: TextureFormat) -> Vec<u8> {
    let mips_offset = size_of::<TextureLayout>().next_multiple_of(align_of::<MipLayout>());

    let mut blob = vec![0; mips_offset + size_of::<MipLayout>() * texture.levels.len()];
    let mut mips = Vec::with_capacity(texture.levels.len());

    for level in &texture.levels {
        let offset = blob.len().next_multiple_of(BLOCK_SIZE);

        blob.resize(offset, 0);
        blob.extend_from_slice(level);

        mips.push(MipLayout {
            offset: offset as u32,
            size: level.len() as u32,
        });
    }

    let layout = TextureLayout {
        width: texture.width,
        height: texture.height,
        mip_count: texture.mip_levels,
        format,

        mips_offset: mips_offset as u32,
    };

    blob[mips_offset..mips_offset + size_of_val(mips.as_slice())].copy_from_slice(cast_slice(&mips));
    blob[..size_of::<TextureLayout>()].copy_from_slice(bytes_of(&layout));

    blob
}
