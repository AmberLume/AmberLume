use settings::EngineSettings;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use anyhow::{bail, Result};
use shipyard::{UniqueViewMut, World};
use logger::{info, warn};
use raw_window_handle::RawDisplayHandle;
use input::{HardwarePointerKeyCodes, InputHandler};
use crate::lifecycle::lifecycle::AmberLumeLifecycle;
use crate::limits::AmberLumeLimits;
use resources::FileReader;
use gpu::SurfaceProvider;
use gpu::ContextProfile;
use gpu::DeviceContext;
use gpu::VulkanLayer;
use gpu::ValidationFeatures;
use gpu::VulkanContext;
use gpu::ResourceFactories;
use gpu::RayTracingContext;
use crate::legacy_render::render::LegacyRender;
use gpu::ResourceContext;
use crate::legacy_render::state::render_state::RenderState;
use gpu::RenderTarget;
use gpu::SurfaceRenderTarget;
use resources::{AlpacaLibrary, ResourceReader};
use gpu::BindingLayout;
use resources::SceneLoader;
use pipeline_store::PipelineStore;
use index_allocator::DeferredDestroy;
use resource_store::ResourceStore;
use gpu::FrameProfiler;
use settings::HardwareCapabilities;
use settings::LegacyRenderSettings;
use settings::EngineSettingsHandler;
use statistics::{AmberLumeStatistics, MetricSnapshots, RenderStatistics};
use ui::UiContext;
use ui::UiRenderer;
use index_allocator::ArcUnwrapOrErr;
use crate::world::physics::physics_context_unique::PhysicsContextUnique;
use crate::world::unique::global_shadow_unique::GlobalShadowUnique;
use crate::world::unique::player_control_unique::PlayerControlUnique;
use crate::world::unique::render_snapshot_unique::RenderSnapshotUnique;
use crate::world::unique::render_view_unique::RenderViewUnique;
use math::{Extent2D, Vec2};
use crate::world::unique::settings_unique::SettingsUnique;
use crate::world::unique::resource_loader_unique::ResourceLoaderUnique;
use crate::world::unique::resource_resolver_unique::ResourceResolverUnique;
use crate::world::unique::terrain_unique::TerrainUnique;
use crate::terrain::terrain::Terrain;
use crate::world::unique::user_input_unique::UserInputUnique;
use crate::world::unique::world_time_unique::WorldTimeUnique;
use crate::rhi::rhi_settings::rhi_settings;
use crate::rhi::shadow_map_format::shadow_map_format;
use renderer::Renderer;
use render_graph::{GraphSettings, ImageCounts};
use render::{FrameSnapshot, PresentMode, Render, RenderFormats, RenderSettings, ShadowSettings};
use metric_store::MetricStore;
use resource_buffers::ResourceBufferLimits;
use rhi::Format;
use rollback::rollback;
use settings::RenderKind;
use stores::Store;
use gpu_layout::Mesh;
use surface::Surface;
use utils::Original;
use vulkan_rhi::VulkanRhi;

pub struct AmberLume {
    limits: AmberLumeLimits,

    vulkan_context: Arc<VulkanContext>,
    device_context: DeviceContext,

    ray_tracing_context: Option<RayTracingContext>,

    settings_handler: EngineSettingsHandler,
    applied_render_settings: LegacyRenderSettings,
    pub input: Option<InputHandler>,

    pub ui_context: UiContext,

    pub world: World,

    render_state: Option<RenderState>,
    renderer: Option<LegacyRender>,
    render: Option<Box<dyn Render>>,
    meshes: Option<Original<Store>>,
    materials: Option<Original<Store>>,
    textures: Option<Original<Store>>,
    render_metric_store: MetricStore,
    resource_metric_store: MetricStore,

    binding_layout: Arc<BindingLayout>,

    resource_context: ResourceContext,
    resource_factories: Arc<ResourceFactories>,
    resource_store: Arc<ResourceStore>,
    pipeline_store: Arc<PipelineStore>,

    pub scene_loader: Arc<SceneLoader>,

    profiler: Arc<FrameProfiler>,

    frame_counter: Arc<AtomicU64>,
    deferred_destroy: Arc<DeferredDestroy>,
    is_paused: AtomicBool,
}

impl AmberLume {
    pub fn new(
        limits: AmberLumeLimits,
        layers: Vec<VulkanLayer>,
        validation_features: Vec<ValidationFeatures>,
        ui_renderer: Arc<dyn UiRenderer>,
        file_reader: Arc<dyn FileReader>,
        display_handle: RawDisplayHandle,
        engine_settings: EngineSettings,
    ) -> Result<Self> {
        let frame_counter = Arc::new(AtomicU64::new(0));
        let deferred_destroy = Arc::new(DeferredDestroy::new(limits.render.frames_in_flight, frame_counter.clone()));
        let input = Some(InputHandler::new());

        let image_counts = ImageCounts {
            textures: limits.render.resource_limits.max_texture_descriptors,
            sampled: limits.render.resource_limits.max_graph_texture_descriptors,
            storage: limits.render.resource_limits.max_storage_image_descriptors,
        };
        let rhi_settings = rhi_settings(
            &layers,
            &validation_features,
            limits.render.frames_in_flight,
            limits.render.staging_size,
            image_counts,
        );
        let graph_settings = GraphSettings {
            initial_cpu_to_gpu_heap_size: 4 * 1024 * 1024,
            initial_gpu_only_heap_size: 16 * 1024 * 1024,
            initial_gpu_to_cpu_heap_size: 64 * 1024,
        };
        let resource_buffer_limits = ResourceBufferLimits {
            meshes: limits.render.resource_limits.max_meshes,
            submeshes: limits.render.resource_limits.max_submeshes,
            materials: limits.render.resource_limits.max_materials,
            submesh_bounds: limits.render.resource_limits.max_submesh_bounds,
            indices: limits.render.resource_limits.max_indices,
            vertices: limits.render.resource_limits.max_vertices,
            uvs: limits.render.resource_limits.max_vertex_uvs,
        };
        let render_formats = RenderFormats {
            target: Format::Bgra8UnormSrgb,
            depth: Format::D32Float,
            normal: Format::Rgba16Float,
            shadow_map: shadow_map_format(limits.render.shadow_map_limits.format),
            shadow: Format::R16Float,
        };
        let shadow_settings = ShadowSettings {
            cascade_count: limits.render.shadow_map_limits.cascade_count,
            max_distance: limits.render.shadow_map_limits.max_distance,

            resolution: limits.render.shadow_map_limits.resolution,

            bias: limits.render.shadow_map_limits.bias,
            normal_bias: limits.render.shadow_map_limits.normal_bias,
            pcf_sample_count: limits.render.shadow_map_limits.pcf_sample_count,
            pcf_world_radius: limits.render.shadow_map_limits.pcf_world_radius,
            cascade_blend_range: limits.render.shadow_map_limits.cascade_blend_range,

            split_lambda: limits.render.shadow_map_limits.split_lambda,
            shadow_caster_extension: limits.render.shadow_map_limits.shadow_caster_extension,

            z_far_sample_stride: limits.render.shadow_map_limits.z_far_sample_stride,
        };
        let render_settings = RenderSettings {
            present_mode: PresentMode::Fifo,
            hdr: false,
            render_scale: 1.0,
            anisotropy: 16.0,
            draws: limits.render.resource_limits.max_draw_calls,
            compute_group_size: limits.render.compute_group_size,
            gpu_timestamp_count: 256,

            rhi: rhi_settings,
            graph: graph_settings,
            limits: resource_buffer_limits,
            images: image_counts,
            formats: render_formats,
            shadows: shadow_settings,
        };

        let context_profile = ContextProfile::from(display_handle, layers, validation_features)?;

        let vulkan_context = Arc::new(VulkanContext::new(context_profile)?);
        let device_context = DeviceContext::new(&vulkan_context)?;

        if engine_settings.render_kind == RenderKind::Legacy && !device_context.physical_device_info.draw_indirect_count {
            bail!("Legacy render requires drawIndirectCount");
        }

        let hardware_capabilities = HardwareCapabilities {
            ray_tracing: device_context.physical_device_info.supports_ray_tracing(),
        };
        let settings_handler = EngineSettingsHandler::new(
            engine_settings.with_hardware_defaults(hardware_capabilities),
        );

        let resource_reader = Arc::new(AlpacaLibrary::new(file_reader)?);

        let ray_tracing_context = hardware_capabilities
            .ray_tracing
            .then(|| RayTracingContext::new(&vulkan_context, &device_context));

        let resource_factories = Arc::new(ResourceFactories::create(&device_context, &ray_tracing_context)?);

        let resource_context = ResourceContext::create(
            &device_context.device,
            device_context.queues.clone(),
            resource_factories.clone(),
            &limits.render.resource_limits,
        )?;

        let binding_layout = Arc::new(BindingLayout::new(
            device_context.device.clone(),
            &limits.render.resource_limits,
            &resource_factories,
            device_context.physical_device_info.supports_ray_tracing(),
            limits.render.frames_in_flight,
        )?);

        let resource_store = Arc::new(ResourceStore::new(
            &limits.render.resource_limits,
            &device_context,
            binding_layout.clone(),
            resource_reader.clone(),
            resource_context.resource_transfer.clone(),
            resource_factories.clone(),
            deferred_destroy.clone(),
        )?);

        let pipeline_store = Arc::new(PipelineStore::new(
            &device_context,
            binding_layout.clone(),
            resource_reader.clone(),
            deferred_destroy.clone(),
        ));

        let ui_context = UiContext::new(ui_renderer)?;

        let scene_loader = Arc::new(SceneLoader::create(resource_reader.clone()));

        let world = World::new();
        world.add_unique(UserInputUnique::new());
        world.add_unique(WorldTimeUnique::new());
        world.add_unique(PlayerControlUnique::new());
        world.add_unique(RenderViewUnique::new());
        world.add_unique(GlobalShadowUnique::new());
        world.add_unique(SettingsUnique::new(settings_handler.current()));
        world.add_unique(RenderSnapshotUnique::new());
        world.add_unique(PhysicsContextUnique::new(
            settings_handler.current(),
            limits.physics_limits.fixed_delta_time,
        ));
        world.add_unique(ResourceLoaderUnique::new(resource_reader.clone()));
        world.add_unique(TerrainUnique::new(Terrain::new(
            resource_store.mesh_provider.clone(),
            resource_store.persistent_resources.default_material(),
        )?));

        let render_state = Some(RenderState::new(
            resource_factories.clone(),
            &limits.render,
            &binding_layout,
            deferred_destroy.clone(),
        )?);

        let profiler = Arc::new(FrameProfiler::new(
            &device_context,
            &resource_factories,
            limits.render.frames_in_flight,
            limits.render.profiler_limits.max_gpu_zones,
        )?);

        let (render, meshes, materials, textures): (
            Option<Box<dyn Render>>,
            Option<Original<Store>>,
            Option<Original<Store>>,
            Option<Original<Store>>,
        ) = match engine_settings.render_kind {
            RenderKind::Vulkan => {
                let (renderer, meshes, materials, textures) = Self::create_vulkan_render(
                    render_settings,
                    resource_reader,
                )?;

                (Some(renderer), Some(meshes), Some(materials), Some(textures))
            },
            RenderKind::Legacy => (None, None, None, None),
        };

        let render_metric_store = MetricStore::create("render");
        let resource_metric_store = MetricStore::create("resources");

        world.add_unique(ResourceResolverUnique::new(
            resource_store.clone(),
            meshes.as_ref().map(|meshes| meshes.duplicate("resource resolver")),
        ));

        let applied_render_settings = settings_handler.current().load().render;

        info!("AmberLume created");

        Ok(Self {
            limits,

            vulkan_context,
            device_context,

            ray_tracing_context,

            settings_handler,
            applied_render_settings,
            input,

            ui_context,

            world,

            render_state,
            renderer: None,
            render,
            meshes,
            materials,
            textures,
            render_metric_store,
            resource_metric_store,

            binding_layout,

            resource_context,
            resource_factories,
            resource_store,
            pipeline_store,

            scene_loader,

            profiler,

            frame_counter,
            deferred_destroy,
            is_paused: AtomicBool::new(false),
        })
    }

    #[rollback]
    fn create_vulkan_render(
        render_settings: RenderSettings,
        resource_reader: Arc<dyn ResourceReader>,
    ) -> Result<(Box<dyn Render>, Original<Store>, Original<Store>, Original<Store>)> {
        let meshes = rollback!(
            Original::create(Store::create(Mesh::DEFAULT_INDEX + 1, render_settings.limits.meshes - 1)),
            meshes.unwrap().destroy()
        );
        let materials = rollback!(
            Original::create(Store::create(0, render_settings.limits.materials)),
            materials.unwrap().destroy()
        );
        let textures = rollback!(
            Original::create(Store::create(0, render_settings.images.textures)),
            textures.unwrap().destroy()
        );

        let renderer = Renderer::<VulkanRhi>::create(
            render_settings,
            resource_reader,
            meshes.duplicate("renderer"),
            materials.duplicate("renderer"),
            textures.duplicate("renderer"),
        )?;

        Ok((Box::new(renderer), meshes, materials, textures))
    }

    pub fn settings_handler(&self) -> &EngineSettingsHandler {
        &self.settings_handler
    }

    fn render_settings(&self) -> LegacyRenderSettings {
        let settings = **self.settings_handler.current().load();

        settings.render
    }

    fn render_graph_out_of_date(&self) -> bool {
        let current = self.settings_handler.current().load().render;
        let applied = self.applied_render_settings;

        (current.rt_shadows.value != applied.rt_shadows.value
            || current.rt_ao.value != applied.rt_ao.value)
            || current.ao_spatial.value != applied.ao_spatial.value
            || current.shadow_enabled.value != applied.shadow_enabled.value
            || current.shadow_denoise.value != applied.shadow_denoise.value
            || current.transmissive_shadows.value != applied.transmissive_shadows.value
    }

    pub fn create_surface_target(
        &self,
        surface_provider: Arc<dyn SurfaceProvider>,
    ) -> Result<Arc<dyn RenderTarget>> {
        let render_settings = self.render_settings();

        let target = SurfaceRenderTarget::create(
            &self.vulkan_context,
            &self.device_context,
            surface_provider,
            render_settings.hdr.value,
            LegacyRender::present_mode(&render_settings),
        )?;

        Ok(Arc::new(target))
    }

    pub fn render(&mut self) -> Result<()> {
        if self.is_paused.load(Ordering::Relaxed) {
            return Ok(());
        }

        if let Some(render) = self.render.as_mut() {
            if !render.is_attached() {
                return Ok(());
            }

            let snapshot = self.world.run(|mut snapshot_unique: UniqueViewMut<RenderSnapshotUnique>| {
                snapshot_unique.snapshot.take()
            });

            let Some(snapshot) = snapshot else {
                warn!("Failed to take render snapshot. Value is None");

                return Ok(());
            };

            self.resource_store.update();

            self.resource_context.resource_transfer.flush_blocking()?;

            let terrain = self.world.run(|mut terrain_unique: UniqueViewMut<TerrainUnique>| {
                terrain_unique.terrain.take_frame()
            });

            let textures = self.textures.as_ref().expect("The texture store lives as long as the render");

            let ui = self.ui_context.build_ui_frame(textures)?;

            let frame_number = self.frame_counter.fetch_add(1, Ordering::Relaxed);

            let mut render_metric_store = self.render_metric_store.open_scope();

            render.render(
                FrameSnapshot {
                    frame_number,
                    snapshot,
                    terrain,
                    ui,
                },
                &mut render_metric_store,
            )?;

            let mut resource_metric_scope = self.resource_metric_store.open_scope();

            render.write_metrics(&mut resource_metric_scope);

            self.pipeline_store.update();

            self.deferred_destroy.cleanup()?;

            return Ok(());
        }

        if let Some(renderer) = self.renderer.as_ref() {
            let want_hdr = renderer.target.hdr_supported()
                && self.settings_handler.current().load().render.hdr.value;

            if want_hdr != renderer.target.is_hdr() {
                renderer.target.set_out_of_date(true);
            }

            let render_scale = self.settings_handler.current().load().render.render_scale.value;
            if renderer.render_resolution_out_of_date(render_scale) {
                renderer.target.set_out_of_date(true);
            }

            let present_mode = self.settings_handler.current().load().render.present_mode.value;
            if present_mode != self.applied_render_settings.present_mode.value {
                renderer.target.set_out_of_date(true);
            }

            if self.render_graph_out_of_date() {
                renderer.target.set_out_of_date(true);
            }
        }

        let needs_invalidate = self
            .renderer
            .as_ref()
            .map(|renderer| renderer.target.is_out_of_date())
            .unwrap_or(false);
        if needs_invalidate {
            self.invalidate_render_target()?;
        }

        let render_settings = self.render_settings();

        let Some(renderer) = self.renderer.as_mut() else { return Ok(()); };

        let extent = renderer.target.extent();
        if extent.width == 0 || extent.height == 0 {
            return Ok(());
        }

        self.world.run(|mut render_view_unique: UniqueViewMut<RenderViewUnique>| {
            render_view_unique.viewport = Vec2::new(extent.width as f32, extent.height as f32);
        });

        let render_snapshot = self.world.run(|mut snapshot_unique: UniqueViewMut<RenderSnapshotUnique>| {
            snapshot_unique.snapshot.take()
        });

        let Some(render_snapshot) = render_snapshot else {
            warn!("Failed to take render snapshot. Value is None");

            return Ok(());
        };

        let retired_meshes = self.resource_store.update();

        self.resource_context.resource_transfer.flush_blocking()?;

        let terrain_frame = self.world.run(|mut terrain_unique: UniqueViewMut<TerrainUnique>| {
            terrain_unique.terrain.take_frame()
        });

        renderer.render_frame(
            &self.device_context,
            &self.limits.render,
            render_snapshot,
            render_settings,
            terrain_frame,
            retired_meshes,
        )?;

        self.pipeline_store.update();

        self.deferred_destroy.cleanup()?;

        self.frame_counter.fetch_add(1, Ordering::Relaxed);

        Ok(())
    }

    pub fn set_render_target_out_of_date(&self) {
        if let Some(renderer) = self.renderer.as_ref() {
            renderer.target.set_out_of_date(true);
        }
    }

    fn invalidate_render_target(&mut self) -> Result<()> {
        info!("Invalidating render target");

        let Some(old_renderer) = self.renderer.take() else { return Ok(()); };

        let new_renderer = old_renderer.invalidate(
            &self.vulkan_context.instance,
            &self.vulkan_context,
            &self.device_context,
            self.ray_tracing_context.as_ref(),
            &self.limits.render,
            self.resource_factories.clone(),
            self.render_settings(),
            self.device_context.physical_device_info.handle,
            self.binding_layout.clone(),
            self.pipeline_store.clone(),
            &self.resource_store.buffers,
            &self.resource_store.mesh_provider.backend,
            &self.resource_store.skeleton_provider.backend,
            self.deferred_destroy.clone(),
        )?;

        self.renderer = Some(new_renderer);
        self.applied_render_settings = self.settings_handler.current().load().render;

        info!("Render target invalidated");

        Ok(())
    }

    pub fn render_ui(&mut self) {
        if self.render.is_none() {
            return;
        }

        let Some(input) = self.input.as_mut() else { return; };

        let cursor_captured = input.button(HardwarePointerKeyCodes::Right, false).is_down();

        if !cursor_captured {
            self.ui_context.handle_input(input);
        }

        let render = RenderStatistics {
            main_culling: None,
            cascade_culling: None,
            cascade_compute: None,
            draw_sort: None,

            hdr_supported: false,
        };

        let render_metric_snapshot = self.render_metric_store.take_snapshot();
        let resource_metric_snapshot = self.resource_metric_store.take_snapshot();

        let metric_snapshots = MetricSnapshots {
            render: render_metric_snapshot,
            resources: resource_metric_snapshot,
        };

        self.ui_context.render_ui(
            input,
            &self.settings_handler,
            &AmberLumeStatistics {
                frame_profile: self.profiler.last_profile(),
                resources: self.resource_store.statistics(),
                pipelines: self.pipeline_store.statistics(),
                render,
                ray_tracing_supported: self.ray_tracing_context.is_some(),
            },
            &metric_snapshots,
            None,
        );
    }

    pub fn destroy(mut self) -> Result<()> {
        if let Some(render) = self.render.take() {
            render.destroy()?;
        }

        self.device_context.queues.all_wait_idle()?;

        if let Some(renderer) = self.renderer.take() {
            let render_state = renderer.destroy(
                &self.vulkan_context,
                &self.device_context,
                &self.resource_factories,
            )?;
            self.render_state = Some(render_state);
        }

        self.world.clear();
        let _ = self.world.remove_unique::<ResourceResolverUnique>();
        let _ = self.world.remove_unique::<ResourceLoaderUnique>();
        let _ = self.world.remove_unique::<TerrainUnique>();

        drop(self.ui_context);

        if let Some(meshes) = self.meshes.take() {
            meshes.unwrap().destroy();
        }

        if let Some(materials) = self.materials.take() {
            materials.unwrap().destroy();
        }

        if let Some(textures) = self.textures.take() {
            textures.unwrap().destroy();
        }

        if let Some(render_state) = self.render_state {
            render_state.destroy(&self.resource_factories)?;
        }

        self.deferred_destroy.destroy_all()?;

        self.resource_store.try_unwrap()?.destroy()?;
        self.pipeline_store.try_unwrap()?.destroy()?;

        self.binding_layout.try_unwrap()?.destroy(&self.resource_factories)?;
        self.resource_context.destroy()?;
        self.profiler.try_unwrap()?.destroy(&self.resource_factories)?;
        self.resource_factories.destroy();

        self.device_context.destroy()?;
        self.vulkan_context.destroy()?;

        info!("AmberLume destroyed gracefully");

        Ok(())
    }
}

impl AmberLumeLifecycle for AmberLume {
    fn attach_render_target(&mut self, target: Arc<dyn RenderTarget>) -> Result<()> {
        if self.renderer.is_some() {
            self.detach_render_target()?;
        }

        let renderer = LegacyRender::create(
            &self.vulkan_context.instance,
            &self.device_context,
            self.ray_tracing_context.as_ref(),
            &self.limits.render,
            target,
            self.resource_factories.clone(),
            self.render_settings(),
            self.device_context.physical_device_info.handle,
            &self.device_context.queues,
            self.pipeline_store.clone(),
            self.binding_layout.clone(),
            &self.resource_store.buffers,
            &self.resource_store.mesh_provider.backend,
            &self.resource_store.skeleton_provider.backend,
            self.deferred_destroy.clone(),
            self.profiler.clone(),
            self.frame_counter.clone(),
            self.render_state.take().unwrap(),
        )?;

        self.renderer = Some(renderer);
        self.applied_render_settings = self.settings_handler.current().load().render;

        info!("AmberLume render target attached");

        Ok(())
    }

    fn detach_render_target(&mut self) -> Result<()> {
        let Some(renderer) = self.renderer.take() else { return Ok(()); };

        self.device_context.queues.all_wait_idle()?;

        let render_state = renderer.destroy(
            &self.vulkan_context,
            &self.device_context,
            &self.resource_factories,
        )?;
        self.render_state = Some(render_state);

        info!("AmberLume render target detached");

        Ok(())
    }

    fn is_render_target_attached(&self) -> bool {
        self.renderer.is_some()
    }

    fn attach_surface(&mut self, surface: &Surface) -> Result<()> {
        let Some(render) = self.render.as_mut() else {
            return Ok(());
        };

        render.attach(surface)?;

        match surface {
            Surface::Window { surface } => self.ui_context.resize(surface.size),
        }

        Ok(())
    }

    fn resize_surface(&mut self, size: Extent2D) -> Result<()> {
        let Some(render) = self.render.as_mut() else {
            return Ok(());
        };

        render.resize(size)?;

        self.ui_context.resize(size);

        Ok(())
    }

    fn detach_surface(&mut self) -> Result<()> {
        let Some(render) = self.render.as_mut() else {
            return Ok(());
        };

        render.detach()
    }

    fn pause(&mut self) {
        self.is_paused.store(true, Ordering::Relaxed);
        info!("AmberLume paused");
    }

    fn resume(&mut self) {
        self.is_paused.store(false, Ordering::Relaxed);
        info!("AmberLume resumed");
    }

    fn is_paused(&self) -> bool {
        self.is_paused.load(Ordering::Relaxed)
    }
}
