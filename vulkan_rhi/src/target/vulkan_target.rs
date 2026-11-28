use crate::device::vulkan_device::VulkanDevice;
use crate::render_surface::vulkan_window_render_surface::VulkanWindowRenderSurface;
use crate::swapchain::swapchain_config::SwapchainConfig;
use crate::swapchain::vulkan_swapchain::VulkanSwapchain;
use crate::target::target_error::target_error;
use crate::target::vulkan_target_image::VulkanTargetImage;
use crate::vulkan_rhi::VulkanRhi;
use ash::vk::{self, Fence, PresentInfoKHR, Semaphore, SemaphoreCreateInfo};
use explicit_rhi::{PresentSettings, RenderSurface, Target, TargetError};
use logger::info;
use math::Extent2D;
use utils::{Duplicate, Original};

pub struct VulkanTarget {
    device: Duplicate<VulkanDevice>,
    surface: VulkanWindowRenderSurface,

    settings: PresentSettings,

    swapchain: Option<Original<VulkanSwapchain>>,
    acquire_semaphores: Vec<Semaphore>,
    next_acquire_semaphore: usize,

    out_of_date: bool,
}

impl Target<VulkanRhi> for VulkanTarget {
    fn create(
        device: &Original<VulkanDevice>,
        surface: VulkanWindowRenderSurface,
        settings: PresentSettings,
    ) -> Result<Self, TargetError> {
        let count = device.physical_device.instance.frames_in_flight + 1;
        let create_info = SemaphoreCreateInfo::default();

        let mut acquire_semaphores = Vec::with_capacity(count as usize);

        for index in 0..count {
            match unsafe { device.handle.create_semaphore(&create_info, None) } {
                Ok(semaphore) => {
                    device.name(semaphore, &format!("acquire semaphore {}", index));

                    acquire_semaphores.push(semaphore);
                }
                Err(result) => {
                    for semaphore in acquire_semaphores {
                        unsafe { device.handle.destroy_semaphore(semaphore, None) };
                    }

                    surface.destroy();

                    return Err(target_error(result));
                }
            }
        }

        info!("Target created");

        Ok(Self {
            device: device.duplicate("target"),
            surface,

            settings,

            swapchain: None,
            acquire_semaphores,
            next_acquire_semaphore: 0,

            out_of_date: true,
        })
    }

    fn resize(&mut self, size: Extent2D) {
        if size == self.surface.size {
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

            let swapchain = VulkanSwapchain::create(
                self.swapchain.as_deref(),
                &self.device,
                &self.surface,
                config,
            );

            if let Some(old) = self.swapchain.take() {
                old.unwrap().destroy(&self.device);
            }

            self.swapchain = Some(Original::create(swapchain?));
            self.out_of_date = false;
        }

        let Some(swapchain) = &self.swapchain else {
            return Ok(None);
        };

        let semaphore = self.acquire_semaphores[self.next_acquire_semaphore];

        let acquired = unsafe {
            self.device.swapchain_loader.acquire_next_image(
                swapchain.swapchain,
                u64::MAX,
                semaphore,
                Fence::null(),
            )
        };

        match acquired {
            Ok((index, suboptimal)) => {
                let image = VulkanTargetImage::create(swapchain, index, semaphore);

                self.next_acquire_semaphore = (self.next_acquire_semaphore + 1) % self.acquire_semaphores.len();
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
        let wait_semaphores = [image.swapchain.images[image.index as usize].present_semaphore];
        let swapchains = [image.swapchain.swapchain];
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
            swapchain.unwrap().destroy(&self.device);
        }

        for semaphore in self.acquire_semaphores {
            unsafe { self.device.handle.destroy_semaphore(semaphore, None) };
        }

        self.surface.destroy();

        info!("Target destroyed");

        idle
    }
}
