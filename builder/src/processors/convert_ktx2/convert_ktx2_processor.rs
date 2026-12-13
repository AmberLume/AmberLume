use std::fs::create_dir_all;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;
use anyhow::{bail, Result};
use dashmap::DashMap;
use parking_lot::Mutex;
use tracing::info;
use crate::build_paths::BuildPaths;
use crate::build_task::{BuildTask, ConvertKTX2Task, CookTextureTask, TextureType};
use crate::cache::Cache;
use crate::dispatcher::Dispatcher;
use crate::processors::processor::Processor;

pub struct ConvertKTX2Processor {
    cache: Arc<Cache>,

    paths: BuildPaths,

    conversions: DashMap<PathBuf, Arc<Mutex<()>>>,
}

impl ConvertKTX2Processor {
    pub fn create(
        cache: Arc<Cache>,
        paths: BuildPaths,
    ) -> Self {
        Self {
            cache,

            paths,

            conversions: DashMap::new(),
        }
    }

    fn call_ktx_create_for(&self, texture_type: &TextureType, input: &Path, output: &Path) -> Result<()> {
        let mut params = vec![
            "create",
            "--encode", "uastc",
            "--uastc-quality", "2",
            "--zstd", "15",
            "--generate-mipmap",
        ];

        let mut type_params = match texture_type {
            TextureType::Color => {
                vec![
                    "--format", "R8G8B8A8_SRGB",
                    "--assign-tf", "srgb",
                ]
            }
            TextureType::Normal => {
                vec![
                    "--format", "R8G8B8A8_UNORM",
                    "--assign-tf", "linear",
                ]
            }
            TextureType::OcclusionRoughnessMetallic => {
                vec![
                    "--format", "R8G8B8A8_UNORM",
                    "--assign-tf", "linear",
                ]
            }
        };

        params.append(&mut type_params);

        params.push(input.to_str().unwrap());
        params.push(output.to_str().unwrap());

        let status = Command::new("ktx")
            .args(&params)
            .status()?;

        if !status.success() {
            bail!("ktx create failed with exit status {}", status);
        }

        Ok(())
    }
}

impl Processor<ConvertKTX2Task> for ConvertKTX2Processor {
    fn process(&self, dispatcher: Arc<Dispatcher>, task: &ConvertKTX2Task) -> Result<()> {
        let target_path = self.paths.intermediate_texture(&task.resource_path);
        let origin_key = task.build_target.entry.to_string_lossy().into_owned();

        let conversion = self.conversions.entry(target_path.clone()).or_default().clone();
        let _converting = conversion.lock();

        if !target_path.exists() {
            info!("Converting to KTX2: {:?}", target_path);

            if let Some(parent) = target_path.parent() {
                create_dir_all(parent)?;
            }

            self.call_ktx_create_for(&task.texture_type, &task.source, &target_path)?;
        } else {
            info!("Cached KTX2 {:?}", target_path);
        }

        self.cache.record_output(&origin_key, target_path.to_string_lossy().into_owned());

        dispatcher.dispatch(BuildTask::CookTexture(CookTextureTask {
            build_target: task.build_target.clone(),

            resource_path: task.resource_path.clone(),

            source: target_path,
        }));

        Ok(())
    }
}
