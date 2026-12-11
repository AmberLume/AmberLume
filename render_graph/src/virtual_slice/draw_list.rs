use crate::virtual_slice::virtual_slice::VirtualSlice;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct DrawList {
    pub commands: VirtualSlice,
    pub draw_count: VirtualSlice,
    pub draw_submeshes: VirtualSlice,
}
