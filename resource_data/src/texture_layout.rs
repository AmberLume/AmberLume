use crate::texture_format::TextureFormat;
use bytemuck::{Pod, Zeroable};

#[repr(C)]
#[derive(Pod, Zeroable, Clone, Copy, Debug, PartialEq)]
pub struct TextureLayout {
    pub width: u32,
    pub height: u32,
    pub mip_count: u32,
    pub format: TextureFormat,

    pub mips_offset: u32,
}
