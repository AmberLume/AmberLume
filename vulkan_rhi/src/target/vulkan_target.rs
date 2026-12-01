use crate::device::vulkan_device::VulkanDevice;
use crate::render_surface::vulkan_window_render_surface::VulkanWindowRenderSurface;
use crate::swapchain::swapchain_config::SwapchainConfig;
use crate::swapchain::vulkan_swapchain::VulkanSwapchain;
use crate::target::acquire_semaphore_ring::AcquireSemaphoreRing;
use crate::target::target_error::target_error;
use crate::target::vulkan_target_image::VulkanTargetImage;
use crate::vulkan_rhi::VulkanRhi;
use ash::vk::{self, Fence, PresentInfoKHR};
use explicit_rhi::{PresentSettings, RenderSurface, Target, TargetError};
use logger::info;
use math::Extent2D;
use utils::{Duplicate, Original};

pub struct VulkanTarget {
    device: Duplicate<VulkanDevice>,
    surface: VulkanWindowRenderSurface,

    settings: PresentSettings,

    swapchain: Option<VulkanSwapchain>,
    acquire_semaphores: AcquireSemaphoreRing,

    out_of_date: bool,
}

impl Target<VulkanRhi> for VulkanTarget {
    fn create(
        device: &Original<VulkanDevice>,
        surface: VulkanWindowRenderSurface,
        settings: PresentSettings,
    ) -> Result<Self, TargetError> {
        let acquire_semaphores = match AcquireSemaphoreRing::create(device) {
            Ok(acquire_semaphores) => acquire_semaphores,
            Err(result) => {
                surface.destroy();

                return Err(target_error(result));
            }
        };

        info!("Target created");

        Ok(Self {
            device: device.duplicate("target"),
            surface,

            settings,

            swapchain: None,
            acquire_semaphores,

            out_of_date: true,
        })
    }

    fn resize(&mut self, size: Extent2D) {
        if size == self.surface.size() {
            return;
        }

        self.surface.resize(size);
        self.out_of_date = true;
    }

    fn set_settings(&mut self, settings: PresentSettings) {
        self.settings = settings;
        self.out_of_date = true;
    }

    fn acquire_next_image(&mut self) -> Result<Option<VulkanTargetImage>, TargetError> {
        if self.out_of_date {
            let config = SwapchainConfig::select(
                &self.surface,
                &self.device.physical_device,
                &self.settings,
            )?;

            if config.extent.is_empty() {
                return Ok(None);
            }

            if self.swapchain.is_some() {
                self.device
                    .queues
                    .graphics
                    .wait_idle(&self.device)
                    .map_err(target_error)?;
            }

            let old = self.swapchain.take();
            let swapchain = VulkanSwapchain::create(old, &self.device, &self.surface, config)?;

            self.swapchain = Some(swapchain);
            self.out_of_date = false;
        }

        let Some(swapchain) = &self.swapchain else {
            return Ok(None);
        };

        let semaphore = self.acquire_semaphores.next();

        let acquired = unsafe {
            self.device.swapchain_loader.acquire_next_image(
                swapchain.handle,
                u64::MAX,
                semaphore,
                Fence::null(),
            )
        };

        match acquired {
            Ok((index, suboptimal)) => {
                let swapchain_image = swapchain.images[index as usize]
                    .duplicate("target image");
                let image = VulkanTargetImage {
                    swapchain_image,
                    index,

                    acquire_semaphore: semaphore,
                };

                self.acquire_semaphores.advance();
                self.out_of_date |= suboptimal;

                Ok(Some(image))
            }
            Err(vk::Result::ERROR_OUT_OF_DATE_KHR) => {
                self.out_of_date = true;

                Ok(None)
            }
            Err(result) => Err(target_error(result)),
        }
    }

    fn present(&mut self, image: VulkanTargetImage) -> Result<(), TargetError> {
        let Some(swapchain) = &self.swapchain else {
            return Ok(());
        };

        let wait_semaphores = [image.swapchain_image.present_semaphore];
        let swapchains = [swapchain.handle];
        let image_indices = [image.index];
        let present_info = PresentInfoKHR::default()
            .wait_semaphores(&wait_semaphores)
            .swapchains(&swapchains)
            .image_indices(&image_indices);

        let presented = self
            .device
            .queues
            .graphics
            .present(&self.device, &present_info);

        match presented {
            Ok(suboptimal) => {
                self.out_of_date |= suboptimal;

                Ok(())
            }
            Err(vk::Result::ERROR_OUT_OF_DATE_KHR) => {
                self.out_of_date = true;

                Ok(())
            }
            Err(result) => Err(target_error(result)),
        }
    }

    fn destroy(self) -> Result<(), TargetError> {
        let idle = self
            .device
            .queues
            .graphics
            .wait_idle(&self.device)
            .map_err(target_error);

        if let Some(swapchain) = self.swapchain {
            swapchain.destroy(&self.device);
        }

        self.acquire_semaphores.destroy(&self.device);

        self.surface.destroy();

        info!("Target destroyed");

        idle
    }
}
