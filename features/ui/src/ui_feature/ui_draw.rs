use bytemuck::{Pod, Zeroable};

#[repr(C)]
#[derive(Pod, Zeroable, Copy, Clone)]
pub(crate) struct UiDraw {
    pub image: u32,
    pub mode: u32,
}
