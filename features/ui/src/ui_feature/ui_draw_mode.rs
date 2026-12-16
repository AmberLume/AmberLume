#[repr(u32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum UiDrawMode {
    Solid = 0,
    Texture = 1,
}
