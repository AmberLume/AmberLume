use anyhow::Result;
use std::sync::Arc;
use gpu::RenderTarget;
use math::Extent2D;
use surface::Surface;

pub trait AmberLumeLifecycle {
    fn attach_render_target(&mut self, target: Arc<dyn RenderTarget>) -> Result<()>;

    fn detach_render_target(&mut self) -> Result<()>;

    fn is_render_target_attached(&self) -> bool;

    fn attach_surface(&mut self, surface: &Surface) -> Result<()>;

    fn resize_surface(&mut self, size: Extent2D) -> Result<()>;

    fn detach_surface(&mut self) -> Result<()>;

    fn pause(&mut self);

    fn resume(&mut self);

    fn is_paused(&self) -> bool;
}
