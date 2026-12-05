use crate::resource_scope::frame_heap::FrameHeap;
use rhi::Rhi;
use utils::Duplicate;

pub(crate) enum BufferSliceSource<R: Rhi> {
    Imported { buffer: Duplicate<R::Buffer> },
    Transient { heap: Duplicate<FrameHeap<R>> },
}
