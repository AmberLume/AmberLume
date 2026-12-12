use crate::device::vulkan_device::VulkanDevice;
use crate::frame::vulkan_frame::VulkanFrame;
use crate::vulkan_rhi::VulkanRhi;
use logger::{info, warn};
use rhi::{Frame, FrameError, FrameRing};
use rollback::rollback;
use utils::Original;

pub struct VulkanFrameRing {
    frames: Vec<VulkanFrame>,
}

impl FrameRing<VulkanRhi> for VulkanFrameRing {
    #[rollback]
    fn create(device: &Original<VulkanDevice>) -> Result<Self, FrameError> {
        let count = device.physical_device.instance.frames_in_flight;

        let frames: Vec<VulkanFrame> = (0..count).map(|_| {
            rollback!(
                VulkanFrame::create(device)?,
                |frame| {
                    if let Err(destroy_error) = frame.destroy() {
                        warn!("Failed to destroy a frame after a failed create: {}", destroy_error);
                    }
                },
            )
        }).collect();

        info!("Frame ring created: {} frames", count);

        Ok(Self {
            frames,
        })
    }

    fn acquire(&mut self, frame_number: u64) -> Result<&mut VulkanFrame, FrameError> {
        let index = (frame_number % self.frames.len() as u64) as usize;

        let frame = &mut self.frames[index];

        frame.reset()?;

        Ok(frame)
    }

    fn destroy(self) -> Result<(), FrameError> {
        let mut destroyed = Ok(());

        for frame in self.frames {
            let result = frame.destroy();

            destroyed = destroyed.and(result);
        }

        info!("Frame ring destroyed");

        destroyed
    }
}
