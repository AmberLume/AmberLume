use anyhow::{Error, Result, anyhow};
use bucket_commands_feature::BucketCommandsFeature;
use entity_commands_feature::EntityCommandsFeature;
use environment_feature::EnvironmentFeature;
use gpu_stores::GpuStore;
use logger::{info, warn};
use main_feature::MainFeature;
use math::Extent2D;
use render::{FrameSnapshot, Render, RenderSettings};
use render_graph::{Graph, ImageBlueprint, ImageSize, VirtualImage};
use resource_backends::MeshBackend;
use resource_buffers::ResourceBuffers;
use resources::ResourceReader;
use rhi::{
    AtomicWrites, ColorSpace, CommandBuffer, Device, DirectStorage, Format, Frame, FrameRing, Image,
    ImageUsage, PhysicalDevice, PhysicalDeviceKind, PresentFormat, PresentSettings, RenderSurface,
    Rhi, Target, TargetImage,
};
use std::sync::Arc;
use stores::Store;
use surface::Surface;
use utils::{Duplicate, Original};

pub struct Renderer<R: Rhi> {
    rhi: R,
    physical_device: Original<R::PhysicalDevice>,
    device: Original<R::Device>,

    direct_storage: Original<R::DirectStorage>,
    atomic_writes: Original<R::AtomicWrites>,
    frame_ring: R::FrameRing,
    target: Option<R::Target>,

    graph: Graph<R, FrameSnapshot>,
    
    target_image: VirtualImage,

    resource_buffers: ResourceBuffers<R>,
    meshes: GpuStore<MeshBackend<R>>,
}

impl<R: Rhi> Renderer<R> {
    pub const TARGET_FORMAT: Format = Format::Bgra8UnormSrgb;

    pub fn create(
        settings: RenderSettings,
        reader: Arc<dyn ResourceReader>,
        meshes: Duplicate<Store>,
    ) -> Result<Self> {
        let rhi = R::create(settings.rhi)?;

        let physical_device = match Self::pick_physical_device(&rhi) {
            Ok(physical_device) => Original::create(physical_device),
            Err(error) => {
                rhi.destroy();

                return Err(error);
            }
        };

        let device = match R::Device::create(&physical_device) {
            Ok(device) => Original::create(device),
            Err(error) => {
                drop(physical_device.unwrap());
                rhi.destroy();

                return Err(error.into());
            }
        };

        let direct_storage = match R::DirectStorage::create(&device, settings.rhi) {
            Ok(direct_storage) => Original::create(direct_storage),
            Err(error) => {
                if let Err(destroy_error) = device.unwrap().destroy() {
                    warn!(
                        "Failed to destroy the device after a failed create: {}",
                        destroy_error
                    );
                }

                drop(physical_device.unwrap());
                rhi.destroy();

                return Err(error.into());
            }
        };

        let frame_ring = match R::FrameRing::create(&device) {
            Ok(frame_ring) => frame_ring,
            Err(error) => {
                if let Err(destroy_error) = direct_storage.unwrap().destroy() {
                    warn!(
                        "Failed to destroy the direct storage after a failed create: {}",
                        destroy_error
                    );
                }

                if let Err(destroy_error) = device.unwrap().destroy() {
                    warn!(
                        "Failed to destroy the device after a failed create: {}",
                        destroy_error
                    );
                }

                drop(physical_device.unwrap());
                rhi.destroy();

                return Err(error.into());
            }
        };

        let mut graph = match Graph::create(&device, settings.rhi.frames_in_flight, settings.graph) {
            Ok(graph) => graph,
            Err(error) => {
                if let Err(destroy_error) = frame_ring.destroy() {
                    warn!(
                        "Failed to destroy the frame ring after a failed create: {}",
                        destroy_error
                    );
                }

                if let Err(destroy_error) = direct_storage.unwrap().destroy() {
                    warn!(
                        "Failed to destroy the direct storage after a failed create: {}",
                        destroy_error
                    );
                }

                if let Err(destroy_error) = device.unwrap().destroy() {
                    warn!(
                        "Failed to destroy the device after a failed create: {}",
                        destroy_error
                    );
                }

                drop(physical_device.unwrap());
                rhi.destroy();

                return Err(error.into());
            }
        };

        let target_image = graph.image_scope().get_placeholder("target");

        let main = graph.image_scope().create_from_description(
            "main",
            ImageBlueprint {
                size: ImageSize::Target { pow: 0 },
                format: Format::Rgba8UnormSrgb,
                usage: ImageUsage {
                    color_attachment: true,
                    depth_attachment: false,
                    copy_destination: false,
                },
                mip_levels: 1,
                array_layers: 1,
            },
        );

        let resource_buffers = match ResourceBuffers::<R>::create(&device, &settings.limits) {
            Ok(resource_buffers) => resource_buffers,
            Err(error) => {
                graph.destroy();

                if let Err(destroy_error) = frame_ring.destroy() {
                    warn!(
                        "Failed to destroy the frame ring after a failed create: {}",
                        destroy_error
                    );
                }

                if let Err(destroy_error) = direct_storage.unwrap().destroy() {
                    warn!(
                        "Failed to destroy the direct storage after a failed create: {}",
                        destroy_error
                    );
                }

                if let Err(destroy_error) = device.unwrap().destroy() {
                    warn!(
                        "Failed to destroy the device after a failed create: {}",
                        destroy_error
                    );
                }

                drop(physical_device.unwrap());
                rhi.destroy();

                return Err(error.into());
            }
        };

        if let Err(error) = Self::add_features(
            &physical_device,
            &device,
            &settings,
            reader.as_ref(),
            &resource_buffers,
            target_image,
            &mut graph,
        ) {
            graph.destroy();
            resource_buffers.destroy();

            if let Err(destroy_error) = frame_ring.destroy() {
                warn!(
                    "Failed to destroy the frame ring after a failed create: {}",
                    destroy_error
                );
            }

            if let Err(destroy_error) = direct_storage.unwrap().destroy() {
                warn!(
                    "Failed to destroy the direct storage after a failed create: {}",
                    destroy_error
                );
            }

            if let Err(destroy_error) = device.unwrap().destroy() {
                warn!(
                    "Failed to destroy the device after a failed create: {}",
                    destroy_error
                );
            }

            drop(physical_device.unwrap());
            rhi.destroy();

            return Err(error);
        }

        let atomic_writes = match R::AtomicWrites::create(&device) {
            Ok(atomic_writes) => Original::create(atomic_writes),
            Err(error) => {
                graph.destroy();
                resource_buffers.destroy();

                if let Err(destroy_error) = frame_ring.destroy() {
                    warn!(
                        "Failed to destroy the frame ring after a failed create: {}",
                        destroy_error
                    );
                }

                if let Err(destroy_error) = direct_storage.unwrap().destroy() {
                    warn!(
                        "Failed to destroy the direct storage after a failed create: {}",
                        destroy_error
                    );
                }

                if let Err(destroy_error) = device.unwrap().destroy() {
                    warn!(
                        "Failed to destroy the device after a failed create: {}",
                        destroy_error
                    );
                }

                drop(physical_device.unwrap());
                rhi.destroy();

                return Err(error.into());
            }
        };

        let mesh_backend = match MeshBackend::create(
            direct_storage.duplicate("mesh backend"),
            atomic_writes.duplicate("mesh backend"),
            &settings.limits,
            &resource_buffers,
        ) {
            Ok(mesh_backend) => mesh_backend,
            Err(error) => {
                atomic_writes.unwrap().destroy();
                graph.destroy();
                resource_buffers.destroy();

                if let Err(destroy_error) = frame_ring.destroy() {
                    warn!(
                        "Failed to destroy the frame ring after a failed create: {}",
                        destroy_error
                    );
                }

                if let Err(destroy_error) = direct_storage.unwrap().destroy() {
                    warn!(
                        "Failed to destroy the direct storage after a failed create: {}",
                        destroy_error
                    );
                }

                if let Err(destroy_error) = device.unwrap().destroy() {
                    warn!(
                        "Failed to destroy the device after a failed create: {}",
                        destroy_error
                    );
                }

                drop(physical_device.unwrap());
                rhi.destroy();

                return Err(error);
            }
        };

        let meshes = GpuStore::create(settings.rhi.frames_in_flight, 2, reader, meshes, mesh_backend);

        info!(
            "Renderer created: {} ({:?})",
            physical_device.name(),
            physical_device.kind()
        );

        Ok(Self {
            rhi,
            physical_device,
            device,

            direct_storage,
            atomic_writes,
            frame_ring,
            target: None,

            graph,
            
            target_image,

            resource_buffers,
            meshes,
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
        target_image: VirtualImage,
        graph: &mut Graph<R, FrameSnapshot>,
    ) -> Result<()> {
        let depth = graph.image_scope().create_from_description(
            "depth",
            ImageBlueprint {
                size: ImageSize::Target { pow: 0 },
                format: Format::D32Float,
                usage: ImageUsage {
                    color_attachment: false,
                    depth_attachment: true,
                    copy_destination: false,
                },
                mip_levels: 1,
                array_layers: 1,
            },
        );

        let mesh_table = graph.buffer_slice_scope().import("meshes", resource_buffers.meshes.duplicate("graph"));
        let submeshes = graph.buffer_slice_scope().import("submeshes", resource_buffers.submeshes.duplicate("graph"));
        let indices = graph.buffer_slice_scope().import("indices", resource_buffers.indices.duplicate("graph"));
        let positions = graph.buffer_slice_scope().import("positions", resource_buffers.positions.duplicate("graph"));
        let normal_tangents = graph.buffer_slice_scope().import("normal tangents", resource_buffers.normal_tangents.duplicate("graph"));

        let entities = graph.buffer_slice_scope().get_cpu_to_gpu_placeholder("entities");
        let commands = graph.buffer_slice_scope().get_gpu_only_placeholder("commands");
        let draw_count = graph.buffer_slice_scope().get_gpu_only_placeholder("draw count");
        let draw_submeshes = graph.buffer_slice_scope().get_gpu_only_placeholder("draw submeshes");

        graph.add(EnvironmentFeature::create(target_image));

        if physical_device.supports_draw_indirect_count() {
            graph.add(EntityCommandsFeature::<R>::create(
                device,
                settings.compute_group_size,
                settings.draws,
                reader,
                entities,
                mesh_table,
                submeshes,
                commands,
                draw_count,
                draw_submeshes,
            )?);
        } else {
            let bucket_commands = BucketCommandsFeature::<R>::create(
                device,
                graph.buffer_slice_scope(),
                settings.compute_group_size,
                settings.limits.submeshes,
                settings.draws,
                reader,
                entities,
                mesh_table,
                submeshes,
                commands,
                draw_count,
                draw_submeshes,
            )?;

            graph.add(bucket_commands);
        }

        graph.add(MainFeature::<R>::create(
            device,
            Self::TARGET_FORMAT,
            reader,
            target_image,
            depth,
            entities,
            draw_submeshes,
            positions,
            normal_tangents,
            indices,
            commands,
            draw_count,
        )?);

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
                format: Self::TARGET_FORMAT,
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

    fn render(&mut self, snapshot: FrameSnapshot) -> Result<()> {
        let Some(target) = self.target.as_mut() else {
            return Err(anyhow!("No surface to render into"));
        };

        let frame = self.frame_ring.acquire(snapshot.frame_number)?;

        self.meshes.update(snapshot.frame_number);

        let Some(image) = target.acquire_next_image()? else {
            return Ok(());
        };

        self.graph.buffer_slice_scope().begin_frame(snapshot.frame_number);

        let command_buffer = frame.command_buffer();

        command_buffer.begin()?;

        self.atomic_writes.flush(command_buffer);

        self.graph.image_scope().set_target_size(&self.device, image.image().size())?;
        self.graph.image_scope().bind(self.target_image, image.image().duplicate("image scope"));

        self.graph.execute(command_buffer, &snapshot)?;

        frame.submit(&image)?;

        target.present(image)?;

        Ok(())
    }

    fn destroy(mut self: Box<Self>) -> Result<()> {
        let detached = self.detach();

        let Self {
            rhi,
            physical_device,
            device,
            direct_storage,
            atomic_writes,
            frame_ring,
            graph,
            resource_buffers,
            meshes,
            ..
        } = *self;

        graph.destroy();
        meshes.destroy();
        atomic_writes.unwrap().destroy();
        resource_buffers.destroy();

        let frame_ring = frame_ring.destroy().map_err(Error::from);
        let direct_storage = direct_storage.unwrap().destroy().map_err(Error::from);
        let device = device.unwrap().destroy().map_err(Error::from);

        drop(physical_device.unwrap());

        rhi.destroy();

        info!("Renderer destroyed");

        detached.and(frame_ring).and(direct_storage).and(device)
    }
}
