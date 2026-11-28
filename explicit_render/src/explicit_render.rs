use crate::frame::clear_color::clear_color;
use anyhow::{Error, Result, anyhow};
use explicit_rhi::{
    CommandBuffer, Device, ExplicitRhi, ExplicitRhiSettings, Frame, FrameRing, ImageState, LoadOp,
    Pass, PhysicalDevice, PhysicalDeviceKind, PresentSettings, RenderSurface, ResourceStateTracker,
    StoreOp, Target, TargetImage,
};
use logger::{info, warn};
use math::Extent2D;
use render::{FrameSnapshot, Render, RenderSettings};
use surface::Surface;
use utils::Original;

pub struct ExplicitRender<Rhi: ExplicitRhi> {
    rhi: Rhi,
    physical_device: Original<Rhi::PhysicalDevice>,
    device: Original<Rhi::Device>,

    frame_ring: Rhi::FrameRing,
    target: Option<Rhi::Target>,
}

impl<Rhi: ExplicitRhi> ExplicitRender<Rhi> {
    pub fn create(settings: ExplicitRhiSettings) -> Result<Self> {
        let rhi = Rhi::create(settings)?;

        let physical_device = match Self::pick_physical_device(&rhi) {
            Ok(physical_device) => Original::create(physical_device),
            Err(error) => {
                rhi.destroy();

                return Err(error);
            }
        };

        let device = match Rhi::Device::create(&physical_device) {
            Ok(device) => Original::create(device),
            Err(error) => {
                drop(physical_device.unwrap());
                rhi.destroy();

                return Err(error.into());
            }
        };

        let frame_ring = match Rhi::FrameRing::create(&device) {
            Ok(frame_ring) => frame_ring,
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

        info!(
            "Explicit render created: {} ({:?})",
            physical_device.name(),
            physical_device.kind()
        );

        Ok(Self {
            rhi,
            physical_device,
            device,

            frame_ring,
            target: None,
        })
    }

    fn pick_physical_device(rhi: &Rhi) -> Result<Rhi::PhysicalDevice> {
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
}

impl<Rhi: ExplicitRhi> Render for ExplicitRender<Rhi> {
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

        let settings = PresentSettings::default();

        self.target = Some(Rhi::Target::create(&self.device, render_surface, settings)?);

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
            return Ok(());
        };

        let frame = self.frame_ring.acquire_next()?;

        let Some(image) = target.acquire_next_image()? else {
            return Ok(());
        };

        let color = clear_color(snapshot.snapshot.time);
        let tracker = self.device.resource_state_tracker();
        let command_buffer = frame.command_buffer();

        command_buffer.begin()?;

        tracker.transition(image.image(), ImageState::ColorAttachment);
        tracker.flush(command_buffer);

        let pass = Rhi::Pass::begin(
            command_buffer,
            image.image(),
            LoadOp::Clear(color),
            StoreOp::Store,
        );

        pass.end(command_buffer);

        tracker.transition(image.image(), ImageState::Present);
        tracker.flush(command_buffer);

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
            frame_ring,
            ..
        } = *self;

        let frame_ring = frame_ring.destroy().map_err(Error::from);
        let device = device.unwrap().destroy().map_err(Error::from);

        drop(physical_device.unwrap());

        rhi.destroy();

        info!("Explicit render destroyed");

        detached.and(frame_ring).and(device)
    }
}
