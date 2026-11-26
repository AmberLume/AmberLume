[← AmberLume](../README.md)

# vulkan_rhi

The Vulkan implementation of [`explicit_rhi`](../explicit_rhi/README.md), written from scratch on `ash`. It does not depend on `gpu`.

---

## Why

- **Vulkan in one place.** Everything that calls Vulkan for the explicit renderer lives here.
- **Only the contract is public.** The crate exports `VulkanRhi`, which implements `ExplicitRhi` and names one Vulkan type per part. Code above sees only the traits, so nothing can call Vulkan past the contract.
- **Parts know each other's Vulkan types.** The associated types give every part the concrete types of the others. A part reads another's `pub(crate)` fields and calls its methods; it changes only its own state.

---

## How

```rust
let renderer = ExplicitRender::<vulkan_rhi::VulkanRhi>::create(settings)?;
```

| Part | Type | Holds |
|---|---|---|
| `ExplicitRhi` | `VulkanRhi` | `Arc<VulkanInstance>`: entry, instance, surface loader, enabled extensions, validation layer, debug messenger, `frames_in_flight` |
| `PhysicalDevice` | `VulkanPhysicalDevice` | the instance, the `VkPhysicalDevice`, its name, kind and queue families |
| `Device` | `VulkanDevice` | its card, the `VkDevice`, the swapchain loader, `DebugUtils`, `VulkanQueues`, the `VulkanResourceStateTracker` |
| `ResourceStateTracker` | `VulkanResourceStateTracker` | the current and the pending state of each image of the device, keyed by the `VkImage` handle of the `VulkanImage`, each behind a lock |
| `Surface` | `VulkanSurface` | the instance, the `VkSurfaceKHR`, the window size |
| `Target` | `VulkanTarget` | the device, its surface, the wanted size and settings, a `VulkanSwapchain`, the ring of acquire semaphores |
| `TargetImage` | `VulkanTargetImage` | the swapchain and the image index, the `SwapchainImage` it holds (its `VulkanImage` and present semaphore), its acquire semaphore |
| `Image` | `VulkanImage` | the `VkImage`, its view, extent and format |
| `FrameRing` | `VulkanFrameRing` | a `VulkanFrame` per frame in flight |
| `Frame` | `VulkanFrame` | the device, its `VulkanCommandBuffer`, the timeline value of its last submission |
| `CommandBuffer` | `VulkanCommandBuffer` | the device, a command pool and the `VkCommandBuffer` from it |
| `Pass` | `VulkanPass` | nothing: one open render pass |

Files follow the parts: `instance/`, `device/`, `queue/`, `surface/`, `target/`, `swapchain/`, `image/`, `format/`, `extent/`, `state/`, `frame/`, `command/`, `pass/`. Each part maps `vk::Result` to its own error type next to it (`device_error`, `target_error`…). Conversions of the contract types are free functions too: `format/vulkan_format`, `extent/vulkan_extent` and `extent/extent_2d`, and in `swapchain/` `vulkan_surface_format`, `vulkan_present_mode` and `vulkan_composite_alpha`.

### Instance

- Vulkan 1.3. Zero frames in flight is `Unsupported`.
- Surface extensions: whichever of `surface`, `wayland_surface`, `xlib_surface`, `xcb_surface`, `win32_surface`, `android_surface` and `metal_surface` the loader offers. Plus `swapchain_colorspace` and `debug_utils` when available.
- Validation: any `Validation` flag enables `VK_LAYER_KHRONOS_validation`. `synchronization`, `best_practices` and `gpu_assisted` become its validation features. A missing layer or feature is a warning, not an error. With validation on, a debug messenger sends errors and warnings to `logger`.
- Parts keep the instance in an `Arc`; `VulkanRhi::destroy` is `InUse` while any of them lives.

### Physical device

- `physical_devices` lists only suitable cards: Vulkan 1.3, `VK_KHR_swapchain` and a graphics queue family. The log names every card and why it was skipped. The renderer picks the card.
- Queue families: the first graphics family, the first compute and the first transfer family without graphics.
- `supports_surface` asks whether the graphics family can present to the surface.

### Device

- Every queue family is requested at creation; queues are taken when their first user appears. Now: the graphics queue.
- Enabled: `VK_KHR_swapchain`; `timelineSemaphore` in `PhysicalDeviceVulkan12Features`; `dynamicRendering` and `synchronization2` in `PhysicalDeviceVulkan13Features`. Vulkan checks them itself: device creation fails when one is not supported.
- `VulkanQueue` keeps the `VkQueue` behind a lock, the queue's timeline semaphore and the last value submitted. Every submit signals the next value.
- `DebugUtils` names handles when `debug_utils` is enabled: queues, timelines, swapchains, images, views, semaphores, command pools and buffers.
- The target, frames and command buffers keep a clone of the renderer's `Arc` of the device. `destroy` waits for the device to be idle and destroys the queues and the device.

### Target

- `create` takes the surface and creates the acquire semaphores. A failure destroys what `create` made and the surface. The renderer has picked a card that can present to the surface; a card that cannot is caught by validation when the swapchain is built.
- One flag, as in legacy: the target is out of date after `create`, `resize`, `set_settings` and a suboptimal or out-of-date acquire or present. `acquire_next_image` rebuilds an out-of-date target first:
  - `SwapchainConfig::select` takes every value from the settings, as before: the first supported format with its color space, present mode and composite alpha, the usage, the image count clamped to the surface, the extent from the surface or the window size;
  - a zero extent (minimized) gives no image, and the target stays out of date;
  - a rebuild waits for the graphics queue to be idle (it also presents), builds the new swapchain from the old one and destroys the old one, which is retired even when the new one fails.
- Out-of-date from `vkAcquireNextImageKHR` gives no image: the frame is skipped, the next acquire rebuilds. Suboptimal gives the image.
- A swapchain image is a `SwapchainImage`: a `VulkanImage` and its present semaphore. `VulkanImage::wrap` takes the `VkImage` the swapchain owns and creates its view; `destroy` destroys the view. The swapchain keeps its images in `Arc`s, and the target's image for a frame holds the same `SwapchainImage`.
- Acquire semaphores are a ring of `frames_in_flight + 1` binary semaphores taken in turn. One comes back after `frames_in_flight + 1` acquires, when the submission that waited on it is done: every `FrameRing::acquire_next` waits for the submission `frames_in_flight` frames back, and the extra semaphore covers an image acquired before its frame. Present semaphores belong to the swapchain images.
- `present` waits on the image's present semaphore. Out-of-date there is not an error: the next acquire rebuilds.
- `destroy` waits for the graphics queue to be idle, then destroys the swapchain, the acquire semaphores and the surface.

### Frames

- `acquire_next` takes the next slot and resets it: the frame waits on the timeline for its last submission, its command buffer resets its pool. The renderer begins the command buffer itself.
- `Frame::submit` ends the command buffer and submits it on the graphics queue, waiting on the acquire semaphore at `COLOR_ATTACHMENT_OUTPUT` and signaling the present semaphore and the next timeline value. The target image is already in `PRESENT_SRC_KHR`: the renderer moved it through the tracker.
- A frame's `destroy` waits on the timeline for its last submission and destroys its command buffer; the ring's `destroy` destroys every frame.

### Pass

- `begin` begins dynamic rendering in `COLOR_ATTACHMENT_OPTIMAL` with the load and store ops and the clear color. The image is already in that layout: the renderer moved it through the tracker.

### Resource states

- The device creates the tracker through `ResourceStateTracker::create` and owns it. The tracker keeps one map from an image's `VkImage` handle to its state: `VulkanImageState`, a layout, an access and a stage. `VulkanImageState::create` turns an `ImageState` into those three.
- An image is registered with its state when it is made: `SwapchainImage::create` registers its image as `Undefined`, which is `UNDEFINED` with no access at `COLOR_ATTACHMENT_OUTPUT`. That is where the frame waits on the acquire semaphore, so the first transition happens after the image is acquired. `VulkanImage::destroy` calls `forget`.
- `transition` keeps the last requested state per image. `flush` replaces each image's state with the requested one and writes the barriers in one `vkCmdPipelineBarrier2`. It skips a request when the layout stays, neither side writes and the current access and stage already cover the requested ones.
- `ColorAttachment` is `COLOR_ATTACHMENT_OPTIMAL` with color attachment read and write at `COLOR_ATTACHMENT_OUTPUT`. `Present` is `PRESENT_SRC_KHR` with no access at `COLOR_ATTACHMENT_OUTPUT`, so the transition after the next acquire also waits on the acquire semaphore.
