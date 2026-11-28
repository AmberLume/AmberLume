use math::Extent2D;
use raw_window_handle::{RawDisplayHandle, RawWindowHandle};

#[derive(Clone, Copy, Debug)]
pub struct WindowSurface {
    pub display: RawDisplayHandle,
    pub window: RawWindowHandle,

    pub size: Extent2D,
}
