use crate::window::window_surface::WindowSurface;

#[derive(Clone, Copy, Debug)]
pub enum Surface {
    Window { surface: WindowSurface },
}
