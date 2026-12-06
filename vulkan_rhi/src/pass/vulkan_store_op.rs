use ash::vk::AttachmentStoreOp;
use rhi::StoreOp;

pub(crate) fn vulkan_store_op(store: StoreOp) -> AttachmentStoreOp {
    match store {
        StoreOp::Store => AttachmentStoreOp::STORE,
        StoreOp::DontCare => AttachmentStoreOp::DONT_CARE,
    }
}
