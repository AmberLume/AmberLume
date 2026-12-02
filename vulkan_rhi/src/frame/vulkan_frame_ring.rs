use crate::device::vulkan_device::VulkanDevice;
use crate::frame::vulkan_frame::VulkanFrame;
use crate::vulkan_rhi::VulkanRhi;
use logger::{info, warn};
use rhi::{Frame, FrameError, FrameRing};
use utils::Original;

pub struct VulkanFrameRing {
    frames: Vec<VulkanFrame>,
    next: usize,
}

impl FrameRing<VulkanRhi> for VulkanFrameRing {
    fn create(device: &Original<VulkanDevice>) -> Result<Self, FrameError> {
        let count = device.physical_device.instance.frames_in_flight;

        let mut frames = Vec::with_capacity(count as usize);

        for index in 0..count {
            match VulkanFrame::create(device, index) {
                Ok(frame) => frames.push(frame),
                Err(error) => {
                    for frame in frames {
                        if let Err(destroy_error) = frame.destroy() {
                            warn!("Failed to destroy a frame after a failed create: {}", destroy_error);
                        }
                    }

                    return Err(error);
                }
            }
        }

        info!("Frame ring created: {} frames", count);

        Ok(Self {
            frames,
            next: 0,
        })
    }

    fn acquire_next(&mut self) -> Result<&mut VulkanFrame, FrameError> {
        let index = self.next;

        self.next = (self.next + 1) % self.frames.len();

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
