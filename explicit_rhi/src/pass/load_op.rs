use crate::image::clear_color::ClearColor;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum LoadOp {
    Clear(ClearColor),
    Load,
    DontCare,
}
