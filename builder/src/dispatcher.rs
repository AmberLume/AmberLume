use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use dashmap::{DashMap, Entry};
use parking_lot::{Condvar, Mutex};
use tracing::error;
use crate::build_paths::BuildPaths;
use crate::cache::Cache;
use crate::processors::processor::Processor;
use crate::processors::shader::shader_processor::ShaderProcessor;
use crate::processors::write_file::write_file_processor::WriteFileProcessor;
use crate::build_task::{BuildTask, BuildTaskKey, BuildTaskStatus};
use crate::processors::convert_ktx2::convert_ktx2_processor::ConvertKTX2Processor;
use crate::processors::cook_texture::cook_texture_processor::CookTextureProcessor;
use crate::processors::assets::extract_assets_processor::ExtractAssetsProcessor;
use crate::processors::route_target::route_target_processor::RouteTargetProcessor;

pub struct Dispatcher {
    route_target_processor: Arc<RouteTargetProcessor>,
    shader_processor: Arc<ShaderProcessor>,
    parse_gltf_processor: Arc<ExtractAssetsProcessor>,
    convert_ktx2_processor: Arc<ConvertKTX2Processor>,
    cook_texture_processor: Arc<CookTextureProcessor>,
    write_processor: Arc<WriteFileProcessor>,

    registry: DashMap<BuildTaskKey, BuildTaskStatus>,

    active_tasks: AtomicUsize,
    completed: Arc<Condvar>,
    guard: Arc<Mutex<bool>>,
}

impl Dispatcher {
    pub fn create(cache: Arc<Cache>, paths: &BuildPaths) -> Self {
        Self {
            route_target_processor: Arc::new(RouteTargetProcessor::create()),
            shader_processor: Arc::new(ShaderProcessor::create(cache.clone(), paths.clone())),
            parse_gltf_processor: Arc::new(ExtractAssetsProcessor::create(cache.clone())),
            convert_ktx2_processor: Arc::new(ConvertKTX2Processor::create(cache.clone(), paths.clone())),
            cook_texture_processor: Arc::new(CookTextureProcessor::create(cache.clone(), paths.clone())),
            write_processor: Arc::new(WriteFileProcessor::create(cache.clone())),

            registry: DashMap::new(),

            active_tasks: AtomicUsize::new(0),
            completed: Arc::new(Condvar::new()),
            guard: Arc::new(Mutex::new(false)),
        }
    }

    pub fn dispatch(self: Arc<Self>, task: BuildTask) {
        let dispatcher = self.clone();

        let key = BuildTaskKey::from_task(&task);

        match self.registry.entry(key.clone()) {
            Entry::Occupied(_) => {
                return;
            },
            Entry::Vacant(entry) => {
                entry.insert(BuildTaskStatus::Started);
                self.active_tasks.fetch_add(1, Ordering::SeqCst);
            }
        }

        rayon::spawn(move || {
            let result = match task {
                BuildTask::RouteTarget(task) => self.route_target_processor.process(dispatcher, &task),
                BuildTask::CompileShader(task) => self.shader_processor.process(dispatcher, &task),
                BuildTask::ExtractScenes(task) => self.parse_gltf_processor.process(dispatcher, &task),
                BuildTask::ConvertKTX2(task) => { self.convert_ktx2_processor.process(dispatcher, &task) },
                BuildTask::CookTexture(task) => self.cook_texture_processor.process(dispatcher, &task),
                BuildTask::WriteFile(task) => self.write_processor.process(dispatcher, &task),
            };

            if let Err(error) = result {
                self.registry.insert(key.clone(), BuildTaskStatus::Failed);

                error!("Error while dispatching task! {}", error);
            } else {
                self.registry.insert(key.clone(), BuildTaskStatus::Completed);
            }

            let remaining = self.active_tasks.fetch_sub(1, Ordering::SeqCst);

            if remaining == 1 {
                let completed = &*self.completed;
                let mut completed_guard = self.guard.lock();

                *completed_guard = true;

                completed.notify_all();
            }
        })
    }

    pub fn wait_all(&self) {
        let completed = &*self.completed;
        let mut completed_guard = self.guard.lock();

        while !*completed_guard && self.active_tasks.load(Ordering::SeqCst) > 0 {
            completed.wait(&mut completed_guard);
        }
    }
}
