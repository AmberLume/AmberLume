use crate::samplers::samplers::Samplers;
use anyhow::{Error, Result, anyhow};
use cascade_shadows_feature::{CascadeComputeFeature, CascadeShadowsFeature, DepthReduceFeature, ShadowResolveFeature};
use culling_feature::{BucketCommandsFeature, EntityCommandsFeature};
use depth_prepass_feature::DepthPrepassFeature;
use environment_feature::EnvironmentFeature;
use frame_staging_feature::FrameStagingFeature;
use gpu_stores::GpuStore;
use logger::{info, warn};
use main_feature::MainFeature;
use ui_feature::UiFeature;
use math::Extent2D;
use metric_store::{MetricNode, MetricScope};
use render::{FrameSnapshot, Render, RenderFormats, RenderSettings};
use render_graph::{DrawList, Graph, ImageBlueprint, ImageSize, ReadbackScope, VirtualImage};
use resource_backends::{MaterialBackend, MeshBackend, TextureBackend};
use resource_buffers::ResourceBuffers;
use resources::ResourceReader;
use rhi::{
    AtomicWrites, Bindless, ColorSpace, CommandBuffer, Device, DirectStorage, Frame, FrameRing, Image,
    ImageUsage, PhysicalDevice, PhysicalDeviceKind, PresentFormat, PresentSettings, RenderSurface,
    Rhi, Target, TargetImage, TimelineScope,
};
use rollback::rollback;
use std::sync::Arc;
use stores::Store;
use surface::Surface;
use utils::{Duplicate, Original};

pub struct Renderer<R: Rhi> {
    rhi: R,
    physical_device: Original<R::PhysicalDevice>,
    device: Original<R::Device>,

    formats: RenderFormats,

    direct_storage: Original<R::DirectStorage>,
    atomic_writes: Original<R::AtomicWrites>,
    bindless: Original<R::Bindless>,
    samplers: Samplers<R>,
    frame_ring: R::FrameRing,
    timeline_scope: R::TimelineScope,
    target: Option<R::Target>,

    graph: Graph<R, FrameSnapshot>,
    
    target_image: VirtualImage,

    resource_buffers: ResourceBuffers<R>,
    textures: GpuStore<TextureBackend<R>>,
    materials: GpuStore<MaterialBackend<R>>,
    meshes: GpuStore<MeshBackend<R>>,

    readback_scope: ReadbackScope<R>,
}

impl<R: Rhi> Renderer<R> {
    #[rollback]
    pub fn create(
        settings: RenderSettings,
        reader: Arc<dyn ResourceReader>,
        meshes: Duplicate<Store>,
        materials: Duplicate<Store>,
        textures: Duplicate<Store>,
    ) -> Result<Self> {
        let rhi = rollback!(R::create(settings.rhi)?, rhi.destroy());

        let physical_device = rollback!(
            Original::create(Self::pick_physical_device(&rhi)?),
            drop(physical_device.unwrap())
        );

        let device = rollback!(
            Original::create(R::Device::create(&physical_device, settings.rhi)?),
            if let Err(destroy_error) = device.unwrap().destroy() {
                warn!("Failed to destroy the device after a failed create: {}", destroy_error);
            }
        );

        let bindless = rollback!(
            Original::create(R::Bindless::create(&device)?),
            bindless.unwrap().destroy()
        );

        let samplers = rollback!(
            Samplers::<R>::create(&device, &bindless, settings.anisotropy)?,
            samplers.destroy()
        );

        let direct_storage = rollback!(
            Original::create(R::DirectStorage::create(&device, settings.rhi)?),
            if let Err(destroy_error) = direct_storage.unwrap().destroy() {
                warn!("Failed to destroy the direct storage after a failed create: {}", destroy_error);
            }
        );

        let frame_ring = rollback!(
            R::FrameRing::create(&device)?,
            if let Err(destroy_error) = frame_ring.destroy() {
                warn!("Failed to destroy the frame ring after a failed create: {}", destroy_error);
            }
        );

        let timeline_scope = rollback!(
            R::TimelineScope::create(&device, settings.gpu_timestamp_count, "timeline scope")?,
            timeline_scope.destroy()
        );

        let resource_buffers = rollback!(
            ResourceBuffers::<R>::create(&device, &settings.limits)?,
            resource_buffers.destroy()
        );

        let mut graph = rollback!(
            Graph::create(&device, &bindless, settings.rhi.frames_in_flight, settings.graph, settings.images)?,
            graph.destroy()
        );

        let target_image = graph.image_scope().get_placeholder("target");

        Self::add_features(
            &physical_device,
            &device,
            &settings,
            reader.as_ref(),
            &resource_buffers,
            &samplers,
            target_image,
            &mut graph,
        )?;

        let atomic_writes = rollback!(
            Original::create(R::AtomicWrites::create(&device)?),
            atomic_writes.unwrap().destroy()
        );

        let texture_backend = TextureBackend::create(
            device.duplicate("texture backend"),
            direct_storage.duplicate("texture backend"),
            bindless.duplicate("texture backend"),
        );

        let material_backend = MaterialBackend::create(
            atomic_writes.duplicate("material backend"),
            &settings.limits,
            textures.duplicate("material backend"),
            &resource_buffers,
        );

        let mesh_backend = MeshBackend::create(
            direct_storage.duplicate("mesh backend"),
            atomic_writes.duplicate("mesh backend"),
            &settings.limits,
            materials.duplicate("mesh backend"),
            &resource_buffers,
        );

        let textures = rollback!(
            GpuStore::create(settings.rhi.frames_in_flight, 2, reader.clone(), textures, texture_backend),
            textures.destroy()
        );
        let materials = rollback!(
            GpuStore::create(settings.rhi.frames_in_flight, 2, reader.clone(), materials, material_backend),
            materials.destroy()
        );
        let meshes = rollback!(
            GpuStore::create(settings.rhi.frames_in_flight, 2, reader, meshes, mesh_backend),
            meshes.destroy()
        );

        let readback_scope = ReadbackScope::create(
            settings.rhi.frames_in_flight,
            graph.buffer_slice_scope().gpu_to_cpu_heap.duplicate("readback scope"),
        );

        info!(
            "Renderer created: {} ({:?})",
            physical_device.name(),
            physical_device.kind()
        );

        Ok(Self {
            rhi,
            physical_device,
            device,

            formats: settings.formats,

            direct_storage,
            atomic_writes,
            bindless,
            samplers,
            frame_ring,
            timeline_scope,
            target: None,

            graph,
            
            target_image,

            resource_buffers,
            textures,
            materials,
            meshes,

            readback_scope,
        })
    }

    fn pick_physical_device(rhi: &R) -> Result<R::PhysicalDevice> {
        let mut physical_devices = rhi.physical_devices()?;

        if physical_devices.is_empty() {
            return Err(anyhow!("No suitable card"));
        }

        let index = physical_devices
            .iter()
            .position(|physical_device| physical_device.kind() == PhysicalDeviceKind::Discrete)
            .unwrap_or(0);

        Ok(physical_devices.swap_remove(index))
    }

    fn add_features(
        physical_device: &Original<R::PhysicalDevice>,
        device: &Original<R::Device>,
        settings: &RenderSettings,
        reader: &dyn ResourceReader,
        resource_buffers: &ResourceBuffers<R>,
        samplers: &Samplers<R>,
        target: VirtualImage,
        graph: &mut Graph<R, FrameSnapshot>,
    ) -> Result<()> {
        let depth = graph.image_scope().create_from_description(
            "depth",
            ImageBlueprint {
                size: ImageSize::Target { pow: 0 },
                format: settings.formats.depth,
                usage: ImageUsage {
                    color_attachment: false,
                    depth_attachment: true,
                    copy_destination: false,
                    upload: false,
                    sampled: true,
                    storage: false,
                },
                mip_levels: 1,
                array_layers: 1,
            },
        );
        let normal = graph.image_scope().create_from_description(
            "normal",
            ImageBlueprint {
                size: ImageSize::Target { pow: 0 },
                format: settings.formats.normal,
                usage: ImageUsage {
                    color_attachment: true,
                    depth_attachment: false,
                    copy_destination: false,
                    upload: false,
                    sampled: true,
                    storage: false,
                },
                mip_levels: 1,
                array_layers: 1,
            },
        );
        let shadow_maps = graph.image_scope().create_from_description(
            "shadow maps",
            ImageBlueprint {
                size: ImageSize::Absolute {
                    extent: Extent2D {
                        width: settings.shadows.resolution,
                        height: settings.shadows.resolution,
                    },
                },
                format: settings.formats.shadow_map,
                usage: ImageUsage {
                    color_attachment: false,
                    depth_attachment: true,
                    copy_destination: false,
                    upload: false,
                    sampled: true,
                    storage: false,
                },
                mip_levels: 1,
                array_layers: settings.shadows.cascade_count,
            },
        );
        let shadow = graph.image_scope().create_from_description(
            "shadow",
            ImageBlueprint {
                size: ImageSize::Target { pow: 0 },
                format: settings.formats.shadow,
                usage: ImageUsage {
                    color_attachment: false,
                    depth_attachment: false,
                    copy_destination: false,
                    upload: false,
                    sampled: true,
                    storage: true,
                },
                mip_levels: 1,
                array_layers: 1,
            },
        );

        let mesh_table = graph.buffer_slice_scope().import("meshes", resource_buffers.meshes.duplicate("graph"));
        let submeshes = graph.buffer_slice_scope().import("submeshes", resource_buffers.submeshes.duplicate("graph"));
        let submesh_bounds = graph.buffer_slice_scope().import("submesh bounds", resource_buffers.submesh_bounds.duplicate("graph"));
        let indices = graph.buffer_slice_scope().import("indices", resource_buffers.indices.duplicate("graph"));
        let materials = graph.buffer_slice_scope().import("materials", resource_buffers.materials.duplicate("graph"));
        let positions = graph.buffer_slice_scope().import("positions", resource_buffers.positions.duplicate("graph"));
        let normal_tangents = graph.buffer_slice_scope().import("normal tangents", resource_buffers.normal_tangents.duplicate("graph"));
        let uvs = graph.buffer_slice_scope().import("uvs", resource_buffers.uvs.duplicate("graph"));

        let camera = graph.buffer_slice_scope().get_cpu_to_gpu_placeholder("camera");
        let scene = graph.buffer_slice_scope().get_cpu_to_gpu_placeholder("scene");
        let entities = graph.buffer_slice_scope().get_cpu_to_gpu_placeholder("entities");
        let camera_culling_view = graph.buffer_slice_scope().get_cpu_to_gpu_placeholder("camera culling view");
        let commands = graph.buffer_slice_scope().get_gpu_only_placeholder("commands");
        let draw_count = graph.buffer_slice_scope().get_gpu_only_placeholder("draw count");
        let draw_submeshes = graph.buffer_slice_scope().get_gpu_only_placeholder("draw submeshes");
        let depth_reduce_result = graph.buffer_slice_scope().get_gpu_only_placeholder("depth reduce result");
        let cascade_culling_views = graph.buffer_slice_scope().get_gpu_only_placeholder("cascade culling views");
        let shadow_cascades = graph.buffer_slice_scope().get_gpu_only_placeholder("shadow cascades");

        let draw_list = DrawList {
            commands,
            draw_count,
            draw_submeshes,
        };
        let shadow_draw_lists = (0..settings.shadows.cascade_count)
            .map(|_| {
                let commands = graph.buffer_slice_scope().get_gpu_only_placeholder("shadow commands");
                let draw_count = graph.buffer_slice_scope().get_gpu_only_placeholder("shadow draw count");
                let draw_submeshes = graph.buffer_slice_scope().get_gpu_only_placeholder("shadow draw submeshes");

                DrawList {
                    commands,
                    draw_count,
                    draw_submeshes,
                }
            })
            .collect::<Vec<_>>();

        graph.add(FrameStagingFeature::create(depth, camera, scene, entities, camera_culling_view));

        if physical_device.supports_draw_indirect_count() {
            let entity_commands = EntityCommandsFeature::<R>::create(
                device,
                graph,
                "camera commands feature",
                settings.compute_group_size,
                settings.draws,
                0,
                reader,
                camera_culling_view,
                entities,
                mesh_table,
                submeshes,
                submesh_bounds,
                materials,
                draw_list,
            )?;

            graph.add(entity_commands)
        } else {
            let bucket_commands = BucketCommandsFeature::<R>::create(
                device,
                graph,
                "camera commands feature",
                settings.compute_group_size,
                settings.limits.submeshes,
                settings.draws,
                0,
                reader,
                camera_culling_view,
                entities,
                mesh_table,
                submeshes,
                submesh_bounds,
                materials,
                draw_list,
            )?;

            graph.add(bucket_commands)
        }

        let depth_prepass = DepthPrepassFeature::<R>::create(
            device,
            graph,
            &settings.formats,
            reader,
            depth,
            normal,
            camera,
            entities,
            positions,
            normal_tangents,
            indices,
            draw_list,
        )?;

        graph.add(depth_prepass);

        let depth_reduce = DepthReduceFeature::<R>::create(
            device,
            graph,
            &settings.shadows,
            reader,
            depth,
            depth_reduce_result,
        )?;

        graph.add(depth_reduce);

        let cascade_compute = CascadeComputeFeature::<R>::create(
            device,
            graph,
            &settings.shadows,
            reader,
            scene,
            camera,
            depth_reduce_result,
            cascade_culling_views,
            shadow_cascades,
        )?;

        graph.add(cascade_compute);

        for (cascade_index, shadow_draw_list) in shadow_draw_lists.iter().enumerate() {
            if physical_device.supports_draw_indirect_count() {
                let cascade_commands = EntityCommandsFeature::<R>::create(
                    device,
                    graph,
                    "cascade commands feature",
                    settings.compute_group_size,
                    settings.draws,
                    cascade_index as u32,
                    reader,
                    cascade_culling_views,
                    entities,
                    mesh_table,
                    submeshes,
                    submesh_bounds,
                    materials,
                    *shadow_draw_list,
                )?;

                graph.add(cascade_commands)
            } else {
                let cascade_commands = BucketCommandsFeature::<R>::create(
                    device,
                    graph,
                    "cascade commands feature",
                    settings.compute_group_size,
                    settings.limits.submeshes,
                    settings.draws,
                    cascade_index as u32,
                    reader,
                    cascade_culling_views,
                    entities,
                    mesh_table,
                    submeshes,
                    submesh_bounds,
                    materials,
                    *shadow_draw_list,
                )?;

                graph.add(cascade_commands)
            }
        }

        let cascade_shadows = CascadeShadowsFeature::<R>::create(
            device,
            graph,
            &settings.formats,
            reader,
            shadow_maps,
            entities,
            positions,
            indices,
            shadow_cascades,
            shadow_draw_lists,
        )?;

        graph.add(cascade_shadows);

        let shadow_resolve = ShadowResolveFeature::<R>::create(
            device,
            graph,
            &settings.shadows,
            reader,
            depth,
            normal,
            shadow_maps,
            shadow,
            samplers.shadow(),
            scene,
            camera,
            shadow_cascades,
        )?;

        graph.add(shadow_resolve);

        let environment = EnvironmentFeature::<R>::create(
            device,
            graph,
            &settings.formats,
            reader,
            target,
            depth,
            scene,
            camera,
        )?;

        graph.add(environment);

        let main = MainFeature::<R>::create(
            device,
            graph,
            &settings.formats,
            reader,
            target,
            depth,
            shadow,
            samplers.linear_clamp(),
            camera,
            scene,
            entities,
            submeshes,
            materials,
            positions,
            normal_tangents,
            uvs,
            indices,
            draw_list,
        )?;

        graph.add(main);

        let ui = UiFeature::<R>::create(
            device,
            graph,
            &settings.formats,
            reader,
            target,
            samplers.linear_clamp(),
        )?;

        graph.add(ui);

        Ok(())
    }
}

impl<R: Rhi> Render for Renderer<R> {
    fn attach(&mut self, surface: &Surface) -> Result<()> {
        self.detach()?;

        let render_surface = self.rhi.render_surface(surface)?;

        match self.physical_device.supports_surface(&render_surface) {
            Ok(true) => {}
            Ok(false) => {
                render_surface.destroy();

                return Err(anyhow!(
                    "{} cannot show frames on the surface",
                    self.physical_device.name()
                ));
            }
            Err(error) => {
                render_surface.destroy();

                return Err(error.into());
            }
        }

        let settings = PresentSettings {
            formats: vec![PresentFormat {
                format: self.formats.target,
                color_space: ColorSpace::SrgbNonlinear,
            }],
            ..PresentSettings::default()
        };

        self.target = Some(R::Target::create(&self.device, render_surface, settings)?);

        info!("Surface attached");

        Ok(())
    }

    fn detach(&mut self) -> Result<()> {
        let Some(target) = self.target.take() else {
            return Ok(());
        };

        target.destroy()?;

        info!("Surface detached");

        Ok(())
    }

    fn is_attached(&self) -> bool {
        self.target.is_some()
    }

    fn resize(&mut self, size: Extent2D) -> Result<()> {
        if let Some(target) = self.target.as_mut() {
            target.resize(size);
        }

        Ok(())
    }

    fn update_settings(&mut self, _settings: RenderSettings) -> Result<()> {
        Ok(())
    }

    fn render(
        &mut self,
        snapshot: FrameSnapshot,
        metric_scope: &mut MetricScope<'_>,
    ) -> Result<()> {
        let Some(target) = self.target.as_mut() else {
            return Err(anyhow!("No surface to render into"));
        };

        let frame = self.frame_ring.acquire(snapshot.frame_number)?;

        self.meshes.update(snapshot.frame_number);
        self.materials.update(snapshot.frame_number);
        self.textures.update(snapshot.frame_number);

        let Some(image) = target.acquire_next_image()? else {
            return Ok(());
        };

        self.graph.buffer_slice_scope().begin_frame(snapshot.frame_number);
        self.readback_scope.begin_frame(snapshot.frame_number);

        let command_buffer = frame.command_buffer();

        command_buffer.begin()?;

        self.bindless.bind(command_buffer);
        self.atomic_writes.flush(command_buffer);

        self.graph.image_scope().set_target_size(image.image().size())?;
        self.graph.image_scope().bind(self.target_image, image.image().duplicate("image scope"));

        let skinned_entities = snapshot
            .snapshot
            .entities
            .iter()
            .filter(|entity| entity.animation.is_some())
            .count() as u32;

        metric_scope.push(MetricNode::Count {
            name: "entities".into(),
            value: snapshot.snapshot.entities.len() as u32,
        });
        metric_scope.push(MetricNode::Count {
            name: "skinned entities".into(),
            value: skinned_entities,
        });
        metric_scope.push(MetricNode::Count {
            name: "debug lines".into(),
            value: snapshot.snapshot.debug_lines.len() as u32,
        });

        self.graph.execute(command_buffer, &snapshot, &mut self.readback_scope, &mut self.timeline_scope, metric_scope)?;

        frame.submit(&image)?;

        target.present(image)?;

        Ok(())
    }

    fn write_metrics(&self, metric_scope: &mut MetricScope<'_>) {
        self.meshes.write_metrics(&mut metric_scope.open_scope("mesh store"));
        self.materials.write_metrics(&mut metric_scope.open_scope("material store"));
        self.textures.write_metrics(&mut metric_scope.open_scope("texture store"));
    }

    fn destroy(mut self: Box<Self>) -> Result<()> {
        let detached = self.detach();

        let Self {
            rhi,
            physical_device,
            device,
            direct_storage,
            atomic_writes,
            bindless,
            samplers,
            frame_ring,
            timeline_scope,
            graph,
            resource_buffers,
            textures,
            materials,
            meshes,
            readback_scope,
            ..
        } = *self;

        readback_scope.destroy();
        graph.destroy();
        meshes.destroy();
        materials.destroy();
        textures.destroy();
        atomic_writes.unwrap().destroy();
        resource_buffers.destroy();
        samplers.destroy();
        bindless.unwrap().destroy();
        timeline_scope.destroy();

        let frame_ring = frame_ring.destroy().map_err(Error::from);
        let direct_storage = direct_storage.unwrap().destroy().map_err(Error::from);
        let device = device.unwrap().destroy().map_err(Error::from);

        drop(physical_device.unwrap());

        rhi.destroy();

        info!("Renderer destroyed");

        detached.and(frame_ring).and(direct_storage).and(device)
    }
}
