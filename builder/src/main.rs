extern crate core;

mod tracing;
mod processors;
mod dispatcher;
mod build_task;
mod build_paths;
mod build_target;
mod manifest;
mod cache;
mod schema;
mod resource_key;
mod cargo_metadata;
mod platform;
mod push_constants;
use std::collections::{BTreeSet, HashMap};
use std::fs::{create_dir_all, read, remove_file};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use ::tracing::{info, warn};
use anyhow::{bail, Result};
use rayon::prelude::*;
use walkdir::WalkDir;
use alpaca::packer::alpaca_writer::AlpacaWriter;
use build_paths::BuildPaths;
use crate::build_target::targets_from;
use crate::build_task::{BuildTask, RouteTarget};
use crate::cargo_metadata::{packages, Package};
use crate::cache::Cache;
use crate::dispatcher::Dispatcher;
use crate::manifest::{generate_manifest, Category};
use crate::platform::Platform;
use crate::processors::assets::writer::image_writer::write_default_images;
use crate::push_constants::generate_push_constants;
use crate::resource_key::resource_key;
use crate::schema::param_schema::ParamSchema;
use resource_data::resource_key::ResourceKey;
use crate::tracing::Tracing;

fn main() -> Result<()> {
    Tracing::initialize();

    let paths = BuildPaths::new()?;
    let packages = packages(&paths.root)?;

    ParamSchema::amberlume().emit(&paths.schema_descriptor)?;
    info!("Wrote parameter schema descriptor to {}", paths.schema_descriptor.display());

    let cache = Arc::new(Cache::load(&paths.cache).unwrap_or_else(|_| Cache::new()));
    let dispatcher = Arc::new(Dispatcher::create(cache.clone(), &paths));

    let mut build_targets = Vec::new();

    for package in &packages {
        let assets = package.manifest_path.parent().unwrap().join("assets");
        let prebuild = paths.prebuild.join(&package.name);

        build_targets.extend(targets_from(&package.name, &assets, &["shaders"], &paths.alpaca, &["shader"]));
        build_targets.extend(targets_from(&package.name, &prebuild, &["models"], &paths.alpaca, &["gltf"]));
    }

    write_default_images(dispatcher.clone(), &cache, &paths)?;

    build_targets.into_par_iter().for_each(|build_target| {
        info!("Working on: {:?}...", build_target.relative_full());

        dispatcher.clone().dispatch(BuildTask::RouteTarget(RouteTarget { build_target }));
    });

    dispatcher.wait_all();

    let live_outputs = cache.live_outputs();

    let mut removed_files = 0;
    for output_path in [&paths.alpaca, &paths.intermediate] {
        for entry in WalkDir::new(output_path).into_iter().filter_map(|entry| entry.ok()) {
            if !entry.file_type().is_file() {
                continue;
            }

            let path = entry.path();

            if live_outputs.contains(path) {
                continue;
            }

            match remove_file(path) {
                Ok(()) => {
                    info!("Removed orphan output {}", path.display());
                    removed_files += 1;
                }
                Err(err) => warn!("Failed to remove orphan output {}: {}", path.display(), err),
            }
        }
    }

    generate_push_constants(&paths, &packages)?;

    pack_all(&paths, &packages)?;

    let (untouched, touched, new) = cache.summary();
    info!(
        "Cache: untouched={}, touched={}, new={} ({} orphan files removed)",
        untouched.len(), touched.len(), new.len(), removed_files,
    );

    cache.save(&paths.cache)?;

    Ok(())
}

struct CategorySpec {
    module: &'static str,
    handle: &'static str,
    extension: &'static str,
    align: u64,
}

const CATEGORY_SPECS: &[CategorySpec] = &[
    CategorySpec { module: "scenes", handle: "SceneResource", extension: "SCENE", align: 32 },
    CategorySpec { module: "meshes", handle: "MeshResource", extension: "MESH", align: 64 },
    CategorySpec { module: "skeletons", handle: "SkeletonResource", extension: "SKELETON", align: 64 },
    CategorySpec { module: "animations", handle: "AnimationResource", extension: "ANIMATION", align: 64 },
    CategorySpec { module: "physical_bodies", handle: "PhysicalBodyResource", extension: "PHYSICAL_BODY", align: 64 },
    CategorySpec { module: "materials", handle: "MaterialResource", extension: "MATERIAL", align: 64 },
    CategorySpec { module: "shaders", handle: "ShaderResource", extension: "spv", align: 64 },
    CategorySpec { module: "textures", handle: "TextureResource", extension: "TEXTURE", align: 64 },
];

fn pack_all(paths: &BuildPaths, packages: &[Package]) -> Result<()> {
    let common = bucket_files(&paths.alpaca);

    let mut manifest_files: HashMap<&'static str, BTreeSet<PathBuf>> = HashMap::new();

    for platform in Platform::ALL {
        let platform_path = paths.platform_textures(&platform);
        let platform_buckets = bucket_files(&platform_path);

        let target_path = paths.platform_assets(&platform);

        create_dir_all(&target_path)?;

        let mut keys = HashMap::new();

        for spec in CATEGORY_SPECS {
            let common_files = common.get(spec.module).map(Vec::as_slice).unwrap_or_default();
            let platform_files = platform_buckets.get(spec.module).map(Vec::as_slice).unwrap_or_default();

            let mut alpaca = AlpacaWriter::create(spec.module, &target_path, spec.align)?;
            pack_files(&mut alpaca, &paths.alpaca, common_files, &mut keys)?;
            pack_files(&mut alpaca, &platform_path, platform_files, &mut keys)?;
            alpaca.pack()?;

            manifest_files
                .entry(spec.module)
                .or_default()
                .extend(common_files.iter().chain(platform_files).cloned());
        }
    }

    let mut package_categories: HashMap<&str, Vec<Category>> = HashMap::new();

    for spec in CATEGORY_SPECS {
        let files = manifest_files.remove(spec.module).unwrap_or_default();

        for package in packages {
            let package_files: Vec<PathBuf> = files.iter()
                .filter(|file| file.starts_with(&package.name))
                .cloned()
                .collect();

            if !package_files.is_empty() {
                package_categories.entry(&package.name).or_default().push(Category {
                    module: spec.module,
                    handle: spec.handle,
                    files: package_files,
                });
            }
        }
    }

    let generated_dir = paths.alpaca.parent().unwrap();

    for (package, categories) in &package_categories {
        generate_manifest(generated_dir, package, categories)?;
    }

    Ok(())
}

fn bucket_files(source_path: &Path) -> HashMap<&'static str, Vec<PathBuf>> {
    let mut buckets: HashMap<&'static str, Vec<PathBuf>> = HashMap::new();

    WalkDir::new(source_path)
        .into_iter()
        .filter_map(|entry| entry.ok())
        .filter(|entry| entry.file_type().is_file())
        .for_each(|entry| {
            let entry_path = entry.path().to_path_buf();

            let relative_path = entry_path.strip_prefix(source_path).unwrap().to_path_buf();

            let extension = relative_path.extension().unwrap().to_str().unwrap();

            if let Some(spec) = CATEGORY_SPECS.iter().find(|spec| spec.extension == extension) {
                buckets.entry(spec.module).or_default().push(relative_path);
            }
        });

    for files in buckets.values_mut() {
        files.sort();
    }

    buckets
}

fn pack_files(
    alpaca: &mut AlpacaWriter,
    source_path: &Path,
    files: &[PathBuf],
    keys: &mut HashMap<ResourceKey, PathBuf>,
) -> Result<()> {
    files.iter().try_for_each(|path| {
        let key = resource_key(path);

        if let Some(packed) = keys.insert(key, path.clone()) {
            bail!("Resource key {:016x} of {} collides with {}", key.value, path.display(), packed.display());
        }

        let data = read(source_path.join(path)).unwrap();

        alpaca.push(key.value, &data).unwrap();

        Ok(())
    })
}
