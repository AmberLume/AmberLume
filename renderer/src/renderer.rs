use crate::frame::clear_color::clear_color;
use anyhow::{Error, Result, anyhow};
use logger::{info, warn};
use math::Extent2D;
use render::{FrameSnapshot, Render, RenderSettings};
use rhi::{
    CommandBuffer, Device, Frame, FrameRing, LoadOp, Pass, PhysicalDevice, PhysicalDeviceKind,
    PresentSettings, RenderSurface, Rhi, RhiSettings, StoreOp, Target, TargetImage,
};
use surface::Surface;
use utils::Original;

pub struct Renderer<Backend: Rhi> {
    rhi: Backend,
    physical_device: Original<Backend::PhysicalDevice>,
    device: Original<Backend::Device>,

    frame_ring: Backend::FrameRing,
    target: Option<Backend::Target>,
}

impl<Backend: Rhi> Renderer<Backend> {
    pub fn create(settings: RhiSettings) -> Result<Self> {
        let rhi = Backend::create(settings)?;

        let physical_device = match Self::pick_physical_device(&rhi) {
            Ok(physical_device) => Original::create(physical_device),
            Err(error) => {
                rhi.destroy();

                return Err(error);
            }
        };

        let device = match Backend::Device::create(&physical_device) {
            Ok(device) => Original::create(device),
            Err(error) => {
                drop(physical_device.unwrap());
                rhi.destroy();

                return Err(error.into());
            }
        };

        let frame_ring = match Backend::FrameRing::create(&device) {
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
            "Renderer created: {} ({:?})",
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

    fn pick_physical_device(rhi: &Backend) -> Result<Backend::PhysicalDevice> {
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

impl<Backend: Rhi> Render for Renderer<Backend> {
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

        self.target = Some(Backend::Target::create(&self.device, render_surface, settings)?);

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
        let command_buffer = frame.command_buffer();

        command_buffer.begin()?;

        let pass = Backend::Pass::begin(
            command_buffer,
            image.image(),
            LoadOp::Clear(color),
            StoreOp::Store,
        );

        pass.end(command_buffer);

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

        info!("Renderer destroyed");

        detached.and(frame_ring).and(device)
    }
}
