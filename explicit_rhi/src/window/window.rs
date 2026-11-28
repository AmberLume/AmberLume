use raw_window_handle::{RawDisplayHandle, RawWindowHandle};

#[derive(Clone, Copy, Debug)]
pub struct Window {
    pub display: RawDisplayHandle,
    pub window: RawWindowHandle,
}
