#[repr(u32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum UiDrawMode {
    Color = 0,
    Image = 1,
    Text = 2,
}
