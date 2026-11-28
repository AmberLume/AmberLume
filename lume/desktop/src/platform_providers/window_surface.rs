use anyhow::Result;
use math::Extent2D;
use surface::{Surface, WindowSurface};
use winit::raw_window_handle::{HasDisplayHandle, HasWindowHandle};
use winit::window::Window;

pub fn window_surface(window: &Window) -> Result<Surface> {
    let inner_size = window.inner_size();

    let surface = WindowSurface {
        display: window.display_handle()?.as_raw(),
        window: window.window_handle()?.as_raw(),

        size: Extent2D {
            width: inner_size.width,
            height: inner_size.height,
        },
    };

    Ok(Surface::Window { surface })
}
