[← AmberLume](../README.md)

# vulkan_rhi

The Vulkan implementation of [`explicit_rhi`](../explicit_rhi/README.md), written from scratch on `ash`. It does not depend on `gpu`.

---

## Why

- **Vulkan in one place.** Everything that calls Vulkan for the explicit renderer lives here.
- **Only the contract is public.** The crate exports `VulkanRhi`, which implements `ExplicitRhi` and names one Vulkan type per part. Code above sees only the traits, so nothing can call Vulkan past the contract.
- **Parts know each other's Vulkan types.** The associated types give every part the concrete types of the others.

---

## How

```rust
let renderer = ExplicitRender::<vulkan_rhi::VulkanRhi>::create(settings)?;
```

| Part | Type | Holds |
|---|---|---|
| `ExplicitRhi` | `VulkanRhi` | `Original<VulkanInstance>`: entry, instance, surface loader, enabled extensions, the debug messenger with validation, `frames_in_flight` |
| `PhysicalDevice` | `VulkanPhysicalDevice` | a duplicate of the instance, the `VkPhysicalDevice`, its name, kind and queue families |
| `Device` | `VulkanDevice` | a duplicate of its card, the `VkDevice`, the swapchain loader, `DebugUtils`, `VulkanQueues`, the `VulkanResourceStateTracker` |
| `ResourceStateTracker` | `VulkanResourceStateTracker` | the current and the pending state of each image of the device, keyed by the `VkImage` handle of the `VulkanImage`, each behind a lock |
| `RenderSurface` | `VulkanWindowRenderSurface` | a duplicate of the instance, the window's `VkSurfaceKHR`, the size the swapchain is built for |
| `Target` | `VulkanTarget` | a duplicate of the device, its render surface, the settings, the `VulkanSwapchain` in an `Original` once it is built, the ring of acquire semaphores and the next one, the out-of-date flag |
| `TargetImage` | `VulkanTargetImage` | a duplicate of the swapchain and the index of its `SwapchainImage` (a `VulkanImage` and a present semaphore), its acquire semaphore |
| `Image` | `VulkanImage` | the `VkImage`, its view, extent and format |
| `FrameRing` | `VulkanFrameRing` | a `VulkanFrame` per frame in flight, the next slot |
| `Frame` | `VulkanFrame` | a duplicate of the device, its `VulkanCommandBuffer`, the timeline value of its last submission |
| `CommandBuffer` | `VulkanCommandBuffer` | a duplicate of the device, a command pool and the `VkCommandBuffer` from it |
| `Pass` | `VulkanPass` | nothing: one open render pass |

Files follow the parts: `instance/`, `device/`, `queue/`, `render_surface/`, `target/`, `swapchain/`, `image/`, `format/`, `state/`, `frame/`, `command/`, `pass/`. Each part maps `vk::Result` to its own error type next to it (`device_error`, `target_error`…). Conversions of the contract types are free functions too: `format/vulkan_format`, and in `swapchain/` `vulkan_surface_format`, `vulkan_present_mode` and `vulkan_composite_alpha`.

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
- Enabled: `VK_KHR_swapchain`; `timelineSemaphore` in `PhysicalDeviceVulkan12Features`; `dynamicRendering` and `synchronization2` in `PhysicalDeviceVulkan13Features`. Vulkan checks them itself: device creation fails when one is not supported.
- `VulkanQueue` keeps the `VkQueue` behind a lock, the queue's timeline semaphore and the last value submitted. Every submit signals the next value.
- `DebugUtils` names handles when `debug_utils` is enabled: queues, timelines, swapchains, images, views, semaphores, command pools and buffers.
- The device keeps a duplicate of its card. The target, frames and command buffers keep a duplicate of the device from the renderer's `Original`. `destroy` waits for the device to be idle and destroys the queues and the device.

### Render surface

- `VulkanRhi::render_surface` matches the `Surface`: a window goes to `VulkanWindowRenderSurface::create` with the instance and its `WindowSurface`: the raw handles and the size. It checks that the instance has every extension `ash_window` needs for the display, `Unsupported` otherwise, then creates the `VkSurfaceKHR` through `ash_window`. The size stays with it: the target builds its swapchain for that size, and `Target::resize` changes it through `RenderSurface::resize`.
- The target takes the render surface and destroys it in its own `destroy`, or when its `create` fails.

### Target

- `create` takes the render surface and creates the acquire semaphores. A failure destroys what `create` made and the render surface. The renderer has checked with `supports_surface` that the card can present to the render surface.
- One flag: the target is out of date after `create`, a `resize` to another size, `set_settings` and a suboptimal or out-of-date acquire or present. `acquire_next_image` rebuilds an out-of-date target first:
  - `SwapchainConfig::select` takes from the settings the first supported format with its color space, present mode and composite alpha, the usage and the image count clamped to the surface; the extent comes from the surface's capabilities or its size. The transform is the surface's current one; one layer, exclusive sharing and clipping are fixed;
  - a zero extent (minimized) gives no image, and the target stays out of date;
  - a rebuild waits for the graphics queue to be idle (it also presents), builds the new swapchain from the old one and destroys the old one, which is retired even when the new one fails.
- Out-of-date from `vkAcquireNextImageKHR` gives no image: the frame is skipped, the next acquire rebuilds. Suboptimal gives the image.
- A swapchain image is a `SwapchainImage`: a `VulkanImage` and its present semaphore. `VulkanImage::wrap` takes the `VkImage` the swapchain owns and creates its view; `destroy` destroys the view. The target keeps the swapchain in an `Original`; the target's image for a frame keeps a duplicate of it and the image index, so a rebuild or `destroy` while an image is still out panics.
- Acquire semaphores are a ring of `frames_in_flight + 1` binary semaphores taken in turn. One comes back after `frames_in_flight + 1` acquires, when the submission that waited on it is done: every `FrameRing::acquire_next` waits for the submission `frames_in_flight` frames back, and the extra semaphore covers an image acquired before its frame. Present semaphores belong to the swapchain images.
- `present` waits on the image's present semaphore. Out-of-date there is not an error: the next acquire rebuilds.
- `destroy` waits for the graphics queue to be idle, then destroys the swapchain, the acquire semaphores and the render surface.

### Frames

- `acquire_next` takes the next slot and resets it: the frame waits on the timeline for its last submission, its command buffer resets its pool. The renderer begins the command buffer itself.
- `Frame::submit` ends the command buffer and submits it on the graphics queue, waiting on the acquire semaphore at `COLOR_ATTACHMENT_OUTPUT` and signaling the present semaphore and the next timeline value. The target image is already in `PRESENT_SRC_KHR`: the renderer moved it through the tracker.
- A frame's `destroy` waits on the timeline for its last submission and destroys its command buffer; the ring's `destroy` destroys every frame.

### Command buffer

- A command buffer is one primary `VkCommandBuffer` from its own `TRANSIENT` pool on the graphics family: `reset` resets the pool, `begin` starts a one-time-submit recording, `destroy` destroys the pool.

### Pass

- `begin` begins dynamic rendering in `COLOR_ATTACHMENT_OPTIMAL` with the load and store ops and the clear color. The image is already in that layout: the renderer moved it through the tracker.

### Resource states

- The device creates the tracker through `ResourceStateTracker::create` and owns it. The tracker keeps one map from an image's `VkImage` handle to its state: `VulkanImageState`, a layout, an access and a stage; requested states wait in a second map until `flush`. `VulkanImageState::create` turns an `ImageState` into those three.
- An image is registered with its state when it is made: `SwapchainImage::create` registers its image as `Undefined`, which is `UNDEFINED` with no access at `COLOR_ATTACHMENT_OUTPUT`. That is where the frame waits on the acquire semaphore, so the first transition happens after the image is acquired. `VulkanImage::destroy` calls `forget`.
- `transition` keeps the last requested state per image. `flush` takes every request and writes the barriers in one `vkCmdPipelineBarrier2`, each making its requested state current. It skips a request, keeping the current state, when the layout stays, neither side writes and the current access and stage already cover the requested ones. A request for an image that is not registered is dropped.
- `ColorAttachment` is `COLOR_ATTACHMENT_OPTIMAL` with color attachment read and write at `COLOR_ATTACHMENT_OUTPUT`. `Present` is `PRESENT_SRC_KHR` with no access at `COLOR_ATTACHMENT_OUTPUT`, so the transition after the next acquire also waits on the acquire semaphore.
