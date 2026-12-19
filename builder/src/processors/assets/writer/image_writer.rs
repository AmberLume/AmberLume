use crate::build_paths::BuildPaths;
use crate::build_task::{BuildTask, ConvertKTX2Task, TextureType};
use crate::cache::{Cache, NodeState};
use crate::dispatcher::Dispatcher;
use crate::platform::Platform;
use anyhow::Result;
use blake3::hash;
use std::fs::{canonicalize, read, remove_file};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use crate::build_target::BuildTarget;
use resource_data::resource_key::ResourceKey;
use crate::processors::assets::adapter::texture_adapter::Texture;
use crate::processors::utils::resource_path;
use crate::resource_key::resource_key;

const DEFAULTS: &str = "defaults";

pub fn write_image(
    dispatcher: Arc<Dispatcher>,
    build_target: &BuildTarget,
    texture: &Texture,
    texture_type: TextureType,
) -> Option<ResourceKey> {
    let image_path = build_target.entry.parent()?.join(&texture.uri);
    let canonicalized = canonicalize(image_path).ok()?;
    let texture_bytes = read(&canonicalized).ok()?;
    let texture_hash = hash(&texture_bytes).to_string();

    let resource_path = resource_path(build_target, &texture_hash, "TEXTURE");
    dispatcher
        .clone()
        .dispatch(BuildTask::ConvertKTX2(ConvertKTX2Task {
            build_target: build_target.clone(),

            resource_path: resource_path.clone(),

            source: canonicalized.clone(),

            texture_type,
        }));

    Some(resource_key(&resource_path))
}

pub fn default_image_path(texture_type: &TextureType) -> PathBuf {
    Path::new(DEFAULTS)
        .join("textures")
        .join(default_image_name(texture_type))
        .with_added_extension("TEXTURE")
}

pub fn write_default_images(dispatcher: Arc<Dispatcher>, cache: &Cache, paths: &BuildPaths) -> Result<()> {
    for texture_type in [TextureType::Color, TextureType::Normal, TextureType::OcclusionRoughnessMetallic] {
        let entry = paths.defaults
            .join("textures")
            .join(default_image_name(&texture_type))
            .with_added_extension("png");

        let build_target = BuildTarget::new(DEFAULTS, &paths.defaults, &paths.alpaca, &entry)
            .expect("A default texture lies in the builder assets");

        let resource_path = default_image_path(&texture_type);
        let origin_key = entry.to_string_lossy().into_owned();

        if cache.touch(&origin_key, hash(&read(&entry)?).into(), Vec::new()) == NodeState::New {
            let intermediate = paths.intermediate_texture(&resource_path);

            if intermediate.exists() {
                remove_file(&intermediate)?;
            }

            for platform in Platform::ALL {
                let platform_texture = paths.platform_texture(&platform, &resource_path);

                if platform_texture.exists() {
                    remove_file(&platform_texture)?;
                }
            }
        }

        cache.clear_outputs(&origin_key);

        dispatcher
            .clone()
            .dispatch(BuildTask::ConvertKTX2(ConvertKTX2Task {
                build_target,

                resource_path,

                source: entry,

                texture_type,
            }));
    }

    Ok(())
}

fn default_image_name(texture_type: &TextureType) -> &'static str {
    match texture_type {
        TextureType::Color => "color",
        TextureType::Normal => "normal",
        TextureType::OcclusionRoughnessMetallic => "occlusion_roughness_metallic",
    }
}
