[← AmberLume](../README.md)

# vulkan_rhi

The Vulkan implementation of [`rhi`](../rhi/README.md), written from scratch on `ash`. It does not depend on `gpu`.

---

## Why

- **Vulkan in one place.** Everything that calls Vulkan for the renderer lives here.
- **Only the contract is public.** The crate exports `VulkanRhi`, which implements `Rhi` and names one Vulkan type per part. Code above sees only the traits, so nothing can call Vulkan past the contract.
- **Parts know each other's Vulkan types.** The associated types give every part the concrete types of the others.

---

## How

```rust
let renderer = Renderer::<vulkan_rhi::VulkanRhi>::create(settings)?;
```

| Part | Type | Holds |
|---|---|---|
| `Rhi` | `VulkanRhi` | `Original<VulkanInstance>`: entry, instance, surface loader, enabled extensions, the debug messenger with validation, `frames_in_flight` |
| `PhysicalDevice` | `VulkanPhysicalDevice` | a duplicate of the instance, the `VkPhysicalDevice`, its name, kind and queue families |
| `Device` | `VulkanDevice` | a duplicate of its card, the `VkDevice`, the swapchain loader, `DebugUtils`, `VulkanQueues`, the memory allocator behind a lock, the `VulkanResourceStateTracker` |
| `RenderSurface` | `VulkanWindowRenderSurface` | a duplicate of the instance, the window's `VkSurfaceKHR`, the size the swapchain is built for |
| `Target` | `VulkanTarget` | a duplicate of the device, its render surface, the settings, the `VulkanSwapchain` in an `Original` once it is built, the `AcquireSemaphoreRing`, the out-of-date flag |
| `TargetImage` | `VulkanTargetImage` | a duplicate of its `SwapchainImage` (the `VulkanImage` in an `Original` and a present semaphore), the image index, its acquire semaphore |
| `Image` | `VulkanImage` | a duplicate of the device, its `ImageDescription`, the `VkImage`, its view, its memory when the image owns it, and the subresource range of the whole image |
| `Buffer` | `VulkanBuffer` | a duplicate of the device, its `BufferDescription`, the `VkBuffer` and its memory |
| `FrameRing` | `VulkanFrameRing` | a `VulkanFrame` per frame in flight, the next slot |
| `Frame` | `VulkanFrame` | a duplicate of the device, its index in the ring, its `VulkanCommandBuffer`, the timeline value of its last submission |
| `CommandBuffer` | `VulkanCommandBuffer` | a duplicate of the device, a command pool and the `VkCommandBuffer` from it |
| `Pass` | `VulkanPass` | nothing: one open render pass |

Files follow the parts: `instance/`, `device/`, `queue/`, `render_surface/`, `target/`, `swapchain/`, `image/`, `buffer/`, `format/`, `state/`, `frame/`, `command/`, `pass/`. Each part maps `vk::Result` to its own error type next to it (`device_error`, `target_error`…). Conversions of the contract types are free functions too: `format/vulkan_format`, `format/vulkan_aspect`, `image/vulkan_image_usage`, `buffer/vulkan_buffer_usage`, `buffer/vulkan_memory_location`, and in `swapchain/` `vulkan_surface_format`, `vulkan_present_mode` and `vulkan_composite_alpha`.

### Instance

- Vulkan 1.3. Zero frames in flight is `Unsupported`.
- Surface extensions: whichever of `surface`, `wayland_surface`, `xlib_surface`, `xcb_surface`, `win32_surface`, `android_surface` and `metal_surface` the loader offers. Plus `swapchain_colorspace` and `debug_utils` when available.
- Validation: any `Validation` flag enables `VK_LAYER_KHRONOS_validation`. `synchronization`, `best_practices` and `gpu_assisted` become its validation features. A missing layer or feature is a warning, not an error. With validation on, a debug messenger sends errors and warnings to `logger`.
- `VulkanRhi` keeps the instance in an `Original`. Cards and render surfaces keep a duplicate of it; `VulkanRhi::destroy` panics while any of them lives.

### Physical device

- `physical_devices` lists only suitable cards: Vulkan 1.3, `VK_KHR_swapchain` and a graphics queue family. The log names every card and why it was skipped. The renderer picks the card.
- Queue families: the first graphics family, the first compute and the first transfer family without graphics.
- `supports_surface` asks whether the graphics family can present to the render surface.

### Device

- The queue families found on the card get one queue each at creation; a queue is taken when its first user appears, so `VulkanQueues` holds only the graphics queue.
- Enabled: `VK_KHR_swapchain`; `timelineSemaphore` and `bufferDeviceAddress` in `PhysicalDeviceVulkan12Features`; `dynamicRendering` and `synchronization2` in `PhysicalDeviceVulkan13Features`. Vulkan checks them itself: device creation fails when one is not supported.
- `VulkanQueue` keeps the `VkQueue` behind a lock, the queue's timeline semaphore and the last value submitted. Every submit signals the next value.
- The device owns the memory allocator (`gpu-allocator`), as legacy `DeviceContext` does: one for images and buffers, made after the queues, with device addresses on for buffers. Images and buffers take their memory from it.
- `DebugUtils` names handles when `debug_utils` is enabled: queues, timelines, swapchains, images, views, semaphores, command pools and buffers.
- The device keeps a duplicate of its card. The target, frames and command buffers keep a duplicate of the device from the renderer's `Original`. `destroy` waits for the device to be idle, drops the allocator, which frees its memory blocks, and destroys the queues and the device.

### Render surface

- `VulkanRhi::render_surface` matches the `Surface`: a window goes to `VulkanWindowRenderSurface::create` with the instance and its `WindowSurface`: the raw handles and the size. It checks that the instance has every extension `ash_window` needs for the display, `Unsupported` otherwise, then creates the `VkSurfaceKHR` through `ash_window`. The size stays with it: the target reads it through `RenderSurface::size`, builds its swapchain for that size and changes it through `RenderSurface::resize`.
- The target takes the render surface and destroys it in its own `destroy`, or when its `create` fails.

### Target

- `create` takes the render surface and creates the `AcquireSemaphoreRing`. A failure destroys what `create` made and the render surface. The renderer has checked with `supports_surface` that the card can present to the render surface.
- One flag: the target is out of date after `create`, a `resize` to another size, `set_settings` and a suboptimal or out-of-date acquire or present. `acquire_next_image` rebuilds an out-of-date target first:
  - `SwapchainConfig::select` takes from the settings the first supported format with its color space, present mode and composite alpha, the usage and the image count clamped to the surface; the extent comes from the surface's capabilities or its size. The transform is the surface's current one; one layer, exclusive sharing and clipping are fixed;
  - a zero extent (minimized) gives no image, and the target stays out of date;
  - a rebuild waits for the graphics queue to be idle (it also presents) and hands the old swapchain to `VulkanSwapchain::create`. It destroys the old swapchain's images first: while building the new swapchain Vulkan may free them and give the new images the same handles, and the tracker keeps states by handle. Then it builds the new swapchain from the old one and destroys the old one, which is retired even when the new one fails.
- Out-of-date from `vkAcquireNextImageKHR` gives no image: the frame is skipped, the next acquire rebuilds. Suboptimal gives the image.
- A swapchain image is a `SwapchainImage`: its `VulkanImage` in an `Original` and its present semaphore. `VulkanImage::create_from_handle` takes the `VkImage` the swapchain owns, a duplicate of the device, its `ImageDescription` (the config's format, extent and usage, one mip level, one layer) and an `ImageViewDescription` (2D): it names the image, works out the subresource range of the whole image, creates the view over it and names the view. `destroy` destroys the view; the `VkImage` stays the swapchain's. The swapchain hands the device to its images as a duplicate, so the device cannot be destroyed while an image lives. The swapchain keeps each `SwapchainImage` in an `Original`; the target's image for a frame keeps a duplicate of its `SwapchainImage` and the image index, and `TargetImage::image` gives the `Original` of the `VulkanImage` to whoever keeps a duplicate of it. A rebuild or `destroy` while an image or a duplicate of it is still held panics.
- Acquire semaphores live in the target's `AcquireSemaphoreRing`: `frames_in_flight + 1` binary semaphores and the next one. An acquire takes the next one; the ring moves on only when the acquire gave an image. One comes back after `frames_in_flight + 1` acquires, when the submission that waited on it is done: every `FrameRing::acquire_next` waits for the submission `frames_in_flight` frames back, and the extra semaphore covers an image acquired before its frame. Present semaphores belong to the swapchain images.
- `present` shows the image by its index on the target's swapchain, waiting on its present semaphore. Out-of-date there is not an error: the next acquire rebuilds.
- `destroy` waits for the graphics queue to be idle, then destroys the swapchain, the acquire semaphores and the render surface.

### Frames

- The ring makes its frames with their indices, `0` to `frames_in_flight - 1`, in the order of the slots.
- `acquire_next` takes the next slot and resets it: the frame waits on the timeline for its last submission, its command buffer resets its pool. The renderer begins the command buffer itself.
- `Frame::submit` moves the target image to `PRESENT` through the device's tracker, then ends the command buffer and submits it on the graphics queue, waiting on the acquire semaphore at `COLOR_ATTACHMENT_OUTPUT` and signaling the present semaphore and the next timeline value.
- A frame's `destroy` waits on the timeline for its last submission and destroys its command buffer; the ring's `destroy` destroys every frame.

### Image

- `Image::create` follows legacy `ManagedImageFactory::allocate`, without a factory: `vkCreateImage` (2D, optimal tiling, exclusive, `UNDEFINED`), memory from the device's allocator (GPU only, not linear), binding, then `create_from_handle` names the image, works out its range and makes its view (2D, or a 2D array for more than one layer). A failure undoes what was made.
- The aspect of the range is not a parameter: `vulkan_aspect` gives it from the format with a full `match`, so a new format does not build until it has its aspect. Reading only the depth or only the stencil of a depth-stencil image is a choice of the view, not of the image; it comes with views in the contract.
- The tracker registers a new image as `UNDEFINED` with no access and no stage: there is nothing to wait for.
- `destroy` forgets the image in the tracker and destroys its view; an image that owns its memory also destroys the `VkImage` and gives the memory back to the allocator. A failure to free the memory panics: it means the allocation is broken.
- The swapchain's usage is kept as the contract's `ImageUsage` and turned into Vulkan flags where they are needed, as the present format is.

### Buffer

- `Buffer::create`: `vkCreateBuffer` (exclusive) with the description's usage and `SHADER_DEVICE_ADDRESS`, memory from the device's allocator in the description's location (linear), binding. A failure undoes what was made.
- Shaders will reach buffers by their address: every buffer is made with `SHADER_DEVICE_ADDRESS`, the device enables `bufferDeviceAddress` and the allocator allocates with device addresses. The address itself is read when a pipeline first needs it.
- `write` copies into the mapped memory of `CpuToGpu` and `GpuToCpu` buffers through the allocation's raw pointer: it takes the buffer by `&`, so no `&mut [u8]` over the memory can be made. A write past the end of the buffer panics before the copy. It needs no barrier: a host write made before the submit is visible to the GPU through the submit itself. `GpuOnly` waits for a staging upload and is a `todo!` until then.
- `destroy` destroys the `VkBuffer` and gives the memory back to the allocator; a failure to free panics, as for images.

### Command buffer

- A command buffer is one primary `VkCommandBuffer` from its own `TRANSIENT` pool on the graphics family: `reset` resets the pool, `begin` starts a one-time-submit recording, `destroy` destroys the pool.

### Pass

- `begin` moves the image to `COLOR_ATTACHMENT` through the device's tracker, then begins dynamic rendering in `COLOR_ATTACHMENT_OPTIMAL` with the load and store ops and the clear color.

### Resource states

- The device creates the tracker and owns it. It is not part of the contract: the pass and `submit` move their images through it. The tracker keeps one map from an image's `VkImage` handle to its state: `VulkanImageState`, a layout, an access and a stage, and the barriers waiting for `flush`. The states are constants of `VulkanImageState`: `UNDEFINED`, `COLOR_ATTACHMENT`, `PRESENT`.
- An image is registered with its state when it is made: `SwapchainImage::create` registers its image as `UNDEFINED`: the `UNDEFINED` layout with no access at `COLOR_ATTACHMENT_OUTPUT`. That is where the frame waits on the acquire semaphore, so the first transition happens after the image is acquired. `VulkanImage::destroy` calls `forget`. Registration is required: registering an image twice, or moving or forgetting an image that is not registered, panics.
- `transition` works out the barrier from the image's current state to the requested one over the image's subresource range, keeps it until `flush` and makes the requested state current. It keeps no barrier when the layout stays, neither side writes and the current access and stage already cover the requested ones. `flush` writes every kept barrier in one `vkCmdPipelineBarrier2`.
- `COLOR_ATTACHMENT` is `COLOR_ATTACHMENT_OPTIMAL` with color attachment read and write at `COLOR_ATTACHMENT_OUTPUT`. `PRESENT` is `PRESENT_SRC_KHR` with no access at `COLOR_ATTACHMENT_OUTPUT`, so the transition after the next acquire also waits on the acquire semaphore.
