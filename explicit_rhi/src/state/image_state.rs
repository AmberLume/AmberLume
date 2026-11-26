#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImageState {
    Undefined,
    ColorAttachment,
    Present,
}
