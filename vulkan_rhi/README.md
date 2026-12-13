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
let renderer = Renderer::<vulkan_rhi::VulkanRhi>::create(settings, reader, meshes)?;
```

| Part | Type | Holds |
|---|---|---|
| `Rhi` | `VulkanRhi` | `Original<VulkanInstance>`: entry, instance, surface loader, enabled extensions, the debug messenger with validation, `frames_in_flight` |
| `PhysicalDevice` | `VulkanPhysicalDevice` | a duplicate of the instance, the `VkPhysicalDevice`, its name, kind, queue families, the extensions its device enables and whether it has `drawIndirectCount` |
| `Device` | `VulkanDevice` | a duplicate of its card, the `VkDevice`, the swapchain loader, `DebugUtils`, `VulkanQueues`, the memory allocator behind a lock, the `VulkanResourceStateTracker` |
| `RenderSurface` | `VulkanWindowRenderSurface` | a duplicate of the instance, the window's `VkSurfaceKHR`, the size the swapchain is built for |
| `Target` | `VulkanTarget` | a duplicate of the device, its render surface, the settings, the `VulkanSwapchain` in an `Original` once it is built, the `AcquireSemaphoreRing`, the out-of-date flag |
| `TargetImage` | `VulkanTargetImage` | a duplicate of its `SwapchainImage` (the `VulkanImage` in an `Original` and a present semaphore), the image index, its acquire semaphore |
| `Image` | `VulkanImage` | a duplicate of the device, its `ImageDescription`, the `VkImage`, its view, its memory when the image owns it, and the subresource range of the whole image |
| `Buffer` | `VulkanBuffer` | a duplicate of the device, its `BufferDescription`, the `VkBuffer`, its memory and its device address |
| `DirectStorage` | `VulkanDirectStorage` | a duplicate of the device, the staging buffer, the number of the last write, the sender of requests, its semaphore and its thread with the `DirectStorageWorker` |
| `AtomicWrites` | `VulkanAtomicWrites` | a duplicate of the device and the requests waiting for `flush` |
| `FrameRing` | `VulkanFrameRing` | a `VulkanFrame` per frame in flight |
| `Frame` | `VulkanFrame` | a duplicate of the device, its `VulkanCommandBuffer`, the timeline value of its last submission |
| `CommandBuffer` | `VulkanCommandBuffer` | a duplicate of the device, a command pool and the `VkCommandBuffer` from it |
| `Pass` | `VulkanPass` | nothing: one open render pass |
| `Pipeline` | `VulkanPipeline` | a duplicate of the device, its `PipelineLayoutHandle` (a `VkPipelineLayout` with only the push constant range) and its `PipelineHandle` |
| `ComputePass` | `VulkanComputePass` | nothing: Vulkan has no compute scope |
| `ComputePipeline` | `VulkanComputePipeline` | a duplicate of the device, its `PipelineLayoutHandle` (a `VkPipelineLayout` with only the push constant range) and its `ComputePipelineHandle` |

Files follow the parts: `instance/`, `device/`, `queue/`, `semaphore/`, `render_surface/`, `target/`, `swapchain/`, `image/`, `buffer/`, `direct_storage/`, `atomic_writes/`, `format/`, `state/`, `frame/`, `command/`, `pass/`, `pipeline/`, `compute_pass/`, `compute_pipeline/`. Each part maps `vk::Result` to its own error type next to it (`device_error`, `target_error`…). Conversions of the contract types are free functions too: `format/vulkan_format`, `format/vulkan_aspect`, `format/vulkan_format_block`, `image/vulkan_image_usage`, `buffer/vulkan_buffer_usage`, `buffer/vulkan_memory_location`, `pass/vulkan_load_op`, `pass/vulkan_store_op`, in `pipeline/` one per type of the description, in the same folders as the types in `rhi` (`shader/vulkan_shader_stage`; `primitive/` `vulkan_primitive_topology`, `vulkan_polygon_mode`, `vulkan_cull_mode`, `vulkan_front_face`; `depth/vulkan_compare_op`; `multisample/vulkan_sample_count`; `blend/` `vulkan_blend_op`, `vulkan_blend_factor`, `vulkan_color_write_mask`), and in `swapchain/` `vulkan_surface_format`, `vulkan_present_mode` and `vulkan_composite_alpha`.

### Instance

- Vulkan 1.3. Zero frames in flight is `Unsupported`.
- Surface extensions: whichever of `surface`, `wayland_surface`, `xlib_surface`, `xcb_surface`, `win32_surface`, `android_surface` and `metal_surface` the loader offers. Plus `swapchain_colorspace` and `debug_utils` when available, and `portability_enumeration` with `ENUMERATE_PORTABILITY_KHR`: MoltenVK is a portability driver, and the loader lists it only for an instance that asks for it.
- Validation: any `Validation` flag enables `VK_LAYER_KHRONOS_validation`. `synchronization`, `best_practices` and `gpu_assisted` become its validation features. A missing layer or feature is a warning, not an error. With validation on, a debug messenger sends errors and warnings to `logger`.
- `VulkanRhi` keeps the instance in an `Original`. Cards and render surfaces keep a duplicate of it; `VulkanRhi::destroy` panics while any of them lives.

### Physical device

- `physical_devices` lists only suitable cards: Vulkan 1.3, `VK_KHR_swapchain` and a graphics queue family. The log names every card and why it was skipped. The renderer picks the card.
- A card keeps the extensions its device enables: `VK_KHR_swapchain`, plus `VK_KHR_portability_subset` when the card offers it, as MoltenVK does: Vulkan requires it then.
- Queue families: the first graphics family, the first compute and the first transfer family without graphics.
- `supports_surface` asks whether the graphics family can present to the render surface.

### Device

- The queue families found on the card get one queue each at creation; a queue is taken when its first user appears, so `VulkanQueues` holds only the graphics queue; `VulkanDirectStorage` takes the transfer queue for itself.
- Enabled: the card's extensions; `multiDrawIndirect` and `drawIndirectFirstInstance` in `PhysicalDeviceFeatures`; `timelineSemaphore` and `bufferDeviceAddress` in `PhysicalDeviceVulkan12Features`, and `drawIndirectCount` there when the card has it (MoltenVK does not); `dynamicRendering`, `synchronization2` and `maintenance4` in `PhysicalDeviceVulkan13Features`; `maintenance4` lets a compute shader take its group size from a specialization constant, which Slang writes as `LocalSizeId`, as legacy enables it. Vulkan checks them itself: device creation fails when one is not supported.
- `VulkanQueue` keeps the `VkQueue` behind a shared lock, its own `TimelineSemaphore` and the last value submitted. Every submit signals the next value, `wait` blocks until the queue reaches a value. `share` gives a second `VulkanQueue` on the same `VkQueue` and lock with its own timeline, as legacy clones the graphics queue for transfers.
- Semaphores live in `semaphore/`. `TimelineSemaphore` is a timeline semaphore that starts at 0, named `<label> timeline`: `wait` blocks the calling thread until it reaches a value, `signal` sets a value from the CPU. `BinarySemaphore` is a binary semaphore named by its label. Their owners destroy them.
- A Vulkan object made in one place and destroyed in another is wrapped in a `*Handle` that is not `Copy`: `InstanceHandle`, `ShaderModuleHandle`, `PipelineLayoutHandle`, `PipelineHandle`, `ComputePipelineHandle`, `SwapchainHandle`. Its `create` holds the create info, the name and the error mapping, its `destroy` the destruction. So the `rollback!` lines of the owners stay one call each, and destroying a handle twice is a use of a moved value the compiler rejects.
- The device owns the memory allocator (`gpu-allocator`), as legacy `DeviceContext` does: one for images and buffers, made after the queues, with device addresses on for buffers. Images and buffers take their memory from it.
- `DebugUtils` names handles when `debug_utils` is enabled: queues, timelines, swapchains, images, views, semaphores, command pools, buffers, pipelines and their layouts.
- The device keeps a duplicate of its card. The target, frames and command buffers keep a duplicate of the device from the renderer's `Original`. `destroy` waits for the device to be idle, drops the allocator, which frees its memory blocks, and destroys the queues and the device.

### Render surface

- `VulkanRhi::render_surface` matches the `Surface`: a window goes to `VulkanWindowRenderSurface::create` with the instance and its `WindowSurface`: the raw handles and the size. It checks that the instance has every extension `ash_window` needs for the display, `Unsupported` otherwise, then creates the `VkSurfaceKHR` through `ash_window`. The size stays with it: the target reads it through `RenderSurface::size`, builds its swapchain for that size and changes it through `RenderSurface::resize`.
- The target takes the render surface and destroys it in its own `destroy`, or when its `create` fails.

### Target

- `create` takes the render surface and creates the `AcquireSemaphoreRing`. A failure destroys what `create` made and the render surface. The renderer has checked with `supports_surface` that the card can present to the render surface.
- One flag: the target is out of date after `create`, a `resize` to another size, `set_settings` and a suboptimal or out-of-date acquire or present. `acquire_next_image` rebuilds an out-of-date target first:
  - `SwapchainConfig::select` takes from the settings the first supported format with its color space, present mode and composite alpha, the usage and the image count clamped to the surface; the extent comes from the surface's capabilities or its size. The transform is the surface's current one; one layer, exclusive sharing and clipping are fixed;
  - a zero extent (minimized) gives no image, and the target stays out of date;
  - a rebuild waits for the graphics queue to be idle (it also presents) and hands the old swapchain to `VulkanSwapchain::create`. It destroys the old swapchain's images first: while building the new swapchain Vulkan may free them and give the new images the same handles, and the tracker keeps states by handle. Then `SwapchainHandle::create` builds the new swapchain from the old one's handle, and the old handle is destroyed, which retires it even when the new one fails.
- Out-of-date from `vkAcquireNextImageKHR` gives no image: the frame is skipped, the next acquire rebuilds. Suboptimal gives the image.
- A swapchain image is a `SwapchainImage`: its `VulkanImage` in an `Original` and its present semaphore. `VulkanImage::create_from_handle` takes the `VkImage` the swapchain owns, a duplicate of the device, its `ImageDescription` (the config's format, extent and usage, one mip level, one layer) and an `ImageViewDescription` (2D): it names the image, works out the subresource range of the whole image, creates the view over it and names the view. `destroy` destroys the view; the `VkImage` stays the swapchain's. The swapchain hands the device to its images as a duplicate, so the device cannot be destroyed while an image lives. The swapchain keeps each `SwapchainImage` in an `Original`; the target's image for a frame keeps a duplicate of its `SwapchainImage` and the image index, and `TargetImage::image` gives the `Original` of the `VulkanImage` to whoever keeps a duplicate of it. A rebuild or `destroy` while an image or a duplicate of it is still held panics.
- Acquire semaphores live in the target's `AcquireSemaphoreRing`: `frames_in_flight + 1` binary semaphores and the next one. An acquire takes the next one; the ring moves on only when the acquire gave an image. One comes back after `frames_in_flight + 1` acquires, when the submission that waited on it is done: every `FrameRing::acquire` waits for the submission `frames_in_flight` frames back, and the extra semaphore covers an image acquired before its frame. Present semaphores belong to the swapchain images.
- `present` shows the image by its index on the target's swapchain, waiting on its present semaphore. Out-of-date there is not an error: the next acquire rebuilds.
- `destroy` waits for the graphics queue to be idle, then destroys the swapchain, the acquire semaphores and the render surface.

### Frames

- The ring makes `frames_in_flight` frames, one per slot.
- `acquire(frame_number)` takes the slot `frame_number % frames_in_flight` and resets it: the frame waits on the timeline for its last submission, its command buffer resets its pool. The renderer begins the command buffer itself.
- `Frame::submit` moves the target image to `PRESENT` through the device's tracker, then ends the command buffer and submits it on the graphics queue, waiting on the acquire semaphore at `COLOR_ATTACHMENT_OUTPUT` and signaling the present semaphore and the next timeline value.
- A frame's `destroy` waits on the timeline for its last submission and destroys its command buffer; the ring's `destroy` destroys every frame.

### Image

- `Image::create` follows legacy `ManagedImageFactory::allocate`, without a factory: `vkCreateImage` (2D, optimal tiling, exclusive, `UNDEFINED`) with the description's usage (`vulkan_image_usage`: `COLOR_ATTACHMENT`, `DEPTH_STENCIL_ATTACHMENT`, `TRANSFER_DST`), memory from the device's allocator (GPU only, not linear), binding, then `create_from_handle` names the image, works out its range and makes its view (2D, or a 2D array for more than one layer). A failure undoes what was made.
- The aspect of the range is not a parameter: `vulkan_aspect` gives it from the format with a full `match`, so a new format does not build until it has its aspect. Reading only the depth or only the stencil of a depth-stencil image is a choice of the view, not of the image; it comes with views in the contract.
- The tracker registers a new image as `UNDEFINED` with no access and no stage: there is nothing to wait for.
- `destroy` forgets the image in the tracker and destroys its view; an image that owns its memory also destroys the `VkImage` and gives the memory back to the allocator. A failure to free the memory panics: it means the allocation is broken.
- The swapchain's usage is kept as the contract's `ImageUsage` and turned into Vulkan flags where they are needed, as the present format is.

### Buffer

- `Buffer::create`: `vkCreateBuffer` with the description's usage (`vulkan_buffer_usage`: `STORAGE_BUFFER`, `INDEX_BUFFER`, `INDIRECT_BUFFER`, `TRANSFER_SRC`, `TRANSFER_DST`) and `SHADER_DEVICE_ADDRESS`, memory from the device's allocator in the description's location (linear), binding. A failure undoes what was made. The tracker registers the buffer with no ranges yet.
- A buffer is concurrent on the graphics and the transfer family when the card has a transfer family of its own, exclusive otherwise, as on MoltenVK. Direct storage writes buffers on the transfer queue and frames read them on the graphics queue; a concurrent buffer needs no ownership transfer between them, as Wicked Engine and Granite make buffers shared between queues. For buffers it costs next to nothing: NVIDIA ignores the sharing mode, and what concurrent sharing costs on AMD is the compression of images.
- Shaders reach buffers by their address: every buffer is made with `SHADER_DEVICE_ADDRESS`, the device enables `bufferDeviceAddress` and the allocator allocates with device addresses. `create` reads the address with `vkGetBufferDeviceAddress` once the memory is bound, as legacy `ManagedBufferFactory` does; `address` returns it.
- `write` copies bytes into the mapped memory of `CpuToGpu` and `GpuToCpu` buffers through the allocation's raw pointer: it takes the buffer by `&`, so no `&mut [u8]` over the memory can be made. A write past the end of the buffer panics before the copy. It needs no barrier: a host write made before the submit is visible to the GPU through the submit itself. Writing `GpuOnly` memory panics: it is written through `DirectStorage`.
- `copy` records one `vkCmdCopyBuffer` region from this buffer into the destination, in the command buffer it is given. Its parameters go from the source to the destination: the source offset and the size, then the destination buffer and its offset; `copy_to_image` takes the source offset, then the image, the mip level and the rows. It states nothing to the tracker yet: direct storage copies on its own queue, and copies in a frame come with the first of them.
- `fill` moves its range to `FILL` through the tracker, writes the kept barriers with `flush` and records `vkCmdFillBuffer`.
- `access` moves the range to the state of the contract's `BufferAccess` (`vulkan_buffer_state`) through the tracker: the barriers wait in the command buffer for the next `flush`, which `dispatch`, `Pass::begin`, `fill` and `submit` write.
- `copy_to_image` moves the destination image to `COPY_DESTINATION` through the device's tracker, then records one `vkCmdCopyBufferToImage` region from the given offset: the given rows of the mip level at its full width, every layer, tightly packed. The region starts at the first row (`imageOffset.y`) and leaves `bufferImageHeight` at 0, so in the buffer a layer takes only the rows of the region and the next layer follows them. The image stays in `COPY_DESTINATION`; whoever uses it next moves it on.
- `destroy` forgets the buffer in the tracker, destroys the `VkBuffer` and gives the memory back to the allocator; a failure to free panics, as for images.

### Direct storage

- `VulkanDirectStorage` is made after the device, from `RhiSettings::staging_size`. It writes into `GpuOnly` buffers and into images the way legacy `TransferContext` does: a staging buffer, its own queue and thread, copies in batches.
- It takes a queue of the transfer family, or shares the graphics one when the card has none. It makes the staging buffer as a `VulkanBuffer` (`copy_source`, `CpuToGpu`, `staging_size` bytes), a `VulkanCommandBuffer` for that queue and a `TimelineSemaphore` for finished writes, and starts the thread `direct storage`. The storage keeps the staging buffer and the semaphore. The thread owns the queue and the command buffer as `DirectStorageWorker`, with duplicates of the device, the staging buffer and the semaphore, and gives them back on join. A failure undoes what was made.
- `write_buffer` and `write_image` never block. Each hands `send` the data and a `DirectStorageDestination`: a duplicate of the buffer with the offset, or of the image with the mip level and all its rows. `send` numbers the write from 1 and sends a `DirectStorageRequest`: the data in a box (`Box<dyn AsRef<[u8]> + Send>`), the destination and the number. Numbering and sending happen under one lock, so requests come in the order of their numbers. The number goes back as the `WriteToken`.
- The thread blocks on the first request, then takes requests while there are any. A request is cut into pieces that fit what is left of the staging buffer: a buffer write by bytes, an image write by whole rows of blocks, the same rows of every layer in one piece. `vulkan_format_block` gives the block of a format with a full `match`, as `vulkan_aspect` gives the aspect: its width and height in texels and its size in bytes, one texel for the formats in use. A piece takes the next range of the staging buffer, aligned to 16 bytes, and the thread cuts the piece's bytes out of the request's data and writes them there with the staging buffer's `write`, once per layer for an image: the only copy of the caller's data. The batch keeps a `DirectStorageCopy` per piece: the staging offset, the size and the destination with the piece's offset or rows. When the staging buffer is full the batch is sent and the request goes on in the next one; a batch is also sent when the requests run out. Every batch starts at the beginning of the staging buffer. A row of blocks of every layer that does not fit even an empty staging buffer panics.
- Two timelines. Sending a batch records one staging `copy` or `copy_to_image` per piece, by its destination, and submits it on the queue, which signals the queue's own timeline; the thread waits for that value, so the staging buffer and the command buffer are free again. Then it drops the batch's copies with their duplicates and writes into the storage's semaphore from the CPU the number of the last write whose last piece has been copied: a write cut over several batches is done with the batch of its last piece. `wait(token)` waits for that number: when it returns, the copy is done and the destination can be destroyed. A number signalled by the GPU would wake the waiter while the thread still holds the duplicates.
- An error in the thread panics. In release `panic = "abort"` takes the process down; in a debug build only the thread dies: the next write panics on the closed channel, and a `wait` for a number that never comes blocks forever.
- `destroy` drops the sender: the thread uploads what is still queued, ends and gives its worker back, which destroys the command buffer and the queue's timeline; then the storage destroys the staging buffer and its semaphore. The device cannot be unwrapped while direct storage lives: the storage and its worker keep duplicates of it.
- Two writes into one range of one buffer in one batch have no order between them. Synchronization validation reports it as `WRITE_AFTER_WRITE`: such a place is a bug to fix.
- An image is moved to `COPY_DESTINATION` from the state the tracker holds for it, not from `UNDEFINED`, so mips of one image and pieces of one mip written in different batches keep each other. After the copy it stays there; the frame moves it into the state it needs on first use. Legacy moved the image from `UNDEFINED` in every batch and then to `SHADER_READ_ONLY_OPTIMAL` on the transfer queue.
- Known: the tracker keeps one state per whole image, so between copies into two mips of one image in one batch it puts a `TRANSFER_DST` → `TRANSFER_DST` write barrier. The copies do not overlap and the barrier is extra; how best to drop it is being thought over. Pieces of one mip never meet in one batch: a write is cut only where the staging buffer is full.
- Direct storage writes only into images the graphics queue has not used yet: a barrier on a transfer queue cannot name the shader stages a graphics state holds, and validation reports it.
- The graphics queue waits for no number of direct storage. Whoever reads the data waits for its tokens on the CPU and only then publishes it, as `MeshBackend` does with its record: the wait on the CPU and the later submit order the copy before the frame. Buffers need no ownership transfer: they are concurrent (see [Buffer](#buffer)).
- Not yet: a written image stays in the transfer family (exclusive) without an ownership transfer. It comes with the first reader of a written image: concurrent sharing would cost images their compression.

### Atomic writes

- `VulkanAtomicWrites` is direct storage without a queue, a thread and a staging buffer: only the requests in a list behind a lock. `write_buffer` queues an `AtomicWriteRequest`: the data in a box, as in direct storage, a duplicate of the destination and the offset.
- `flush(command_buffer)` takes the requests in order, into the command buffer it is given. The tracker moves a request's destination range to `UPDATE` and writes the barrier; then the request's bytes go in pieces of at most 64 KB (`UPDATE_LIMIT`, the most one `vkCmdUpdateBuffer` takes), a command per piece, straight from the data.
- The commands are updates, not copies as in direct storage. `vkCmdUpdateBuffer` takes any pointer to memory of the CPU, and the driver takes the bytes into the command buffer when the command is recorded: so the data need no staging buffer, nothing is laid out, and no slot per frame in flight is needed. A copy would read its source only when the GPU runs the frame.
- The data and the duplicate of the destination are dropped as soon as the update is recorded. The destination still outlives the frame: the renderer destroys its buffers after `detach`, which waits for the graphics queue to be idle.
- The lock is held for the whole `flush`: a write that comes meanwhile waits for it and goes into the next frame.

### Command buffer

- A command buffer is one primary `VkCommandBuffer` from its own `TRANSIENT` pool on the family of the queue it is made for: inside the backend `VulkanCommandBuffer::create(device, queue)` takes the queue, the contract's `create(device)` makes it for the graphics queue. `reset` resets the pool, `begin` starts a one-time-submit recording, `destroy` destroys the pool. It also keeps the barriers the tracker has worked out for it until `flush`, images and buffers in two lists behind locks, so `transition_image`, `transition_buffer` and `flush` take it by `&`.

### Pipeline

- `Pipeline::create` follows legacy `PipelineBackend::create`: a `ShaderModuleHandle` from each stage's SPIR-V (the bytes are read as `u32` words without a copy; code not aligned to 4 bytes is an error), entry points from `fn_name`, no vertex input, input assembly without primitive restart, one viewport and one scissor set by the pass, rasterization with the polygon mode, cull mode, front face and depth bias, line width 1, multisampling with `msaa_samples`, the depth test, write and compare without stencil or bounds, one blend attachment per color format with the write mask (color and alpha blend when `blend_enabled`, the alpha blend op `ADD` unless `alpha_blend` says otherwise), dynamic `VIEWPORT` and `SCISSOR`, and `PipelineRenderingCreateInfo` with the view mask, the color formats and the depth format or `UNDEFINED`.
- The layout, a `PipelineLayoutHandle`, has no descriptor sets: one push constant range from offset 0 of `push_constants_size` bytes for `ALL_GRAPHICS`, none when the size is 0. Legacy took the layout from the binding layout registry.
- `PipelineHandle::create` builds all the state above and calls `vkCreateGraphicsPipelines` with `PipelineCache::null()`: the call blocks until the pipeline is built. The shader modules are destroyed right after it; a failure undoes what was made. The layout is named `<label> layout`, the pipeline `<label>`. `destroy` destroys the pipeline and its layout.

### Pass

- `begin` moves every color image to `COLOR_ATTACHMENT` and the depth image to `DEPTH_ATTACHMENT` through the device's tracker and writes the barriers with one `flush`, then begins dynamic rendering over the size of the first color image, or of the depth image without colors: the colors in `COLOR_ATTACHMENT_OPTIMAL` with their clear colors, the depth in `DEPTH_STENCIL_ATTACHMENT_OPTIMAL` with its clear depth and stencil 0. `vulkan_load_op` and `vulkan_store_op` give the ops. It sets no viewport and no scissor.
- `set_viewport`, `set_scissor`, `bind_pipeline`, `push_constants`, `bind_index_buffer` and `draw_indexed` record one command each: `vkCmdSetViewport` with the area in floats and the depth range, not flipped, as legacy `set_render_area`; `vkCmdSetScissor` with the area; `vkCmdBindPipeline` at the graphics bind point; `vkCmdPushConstants` with the bytes of the `Pod` value from offset 0 for `ALL_GRAPHICS` into the pipeline's layout; `vkCmdBindIndexBuffer` with `UINT32` from the offset; `vkCmdDrawIndexed`.
- `draw_indexed_indirect_count` records `vkCmdDrawIndexedIndirectCount` when the card has `drawIndirectCount`, otherwise `vkCmdDrawIndexedIndirect` on `max_draw_count` commands: the contract keeps the commands past the count empty, so they draw nothing. The stride is the size of `VkDrawIndexedIndirectCommand`.

### Compute pipeline

- `ComputePipeline::create`: a `PipelineLayoutHandle` with one push constant range from offset 0 of `push_constants_size` bytes for `COMPUTE` (none when the size is 0), a `ShaderModuleHandle` from the SPIR-V read as `u32` words, and a `ComputePipelineHandle` that calls `vkCreateComputePipelines` with `PipelineCache::null()` and the entry point from `fn_name`. The specialization constants go into a `VkSpecializationInfo`, four bytes each in their order, and the stage gets it only when there are any, as legacy `pipeline_store` does. The module is destroyed right after; a failure undoes what was made. The layout is named `<label> layout`, the pipeline `<label>`. `destroy` destroys the pipeline and its layout.

### Compute pass

- `begin` and `end` record nothing. `bind_pipeline` binds at the compute bind point, `push_constants` writes the bytes for `COMPUTE`, `dispatch` writes the kept barriers with `flush`, then `vkCmdDispatch`.

### Resource states

- The device creates the tracker and owns it. It is not part of the contract: the pass, `submit` and `Buffer::copy_to_image` move their images through it, `Buffer::fill` and `Buffer::access` their buffer ranges. The tracker keeps one map from an image's `VkImage` handle to its state: `VulkanImageState`, a layout, an access and a stage. A second map keeps the ranges of a buffer with their states by its `VkBuffer` handle. The barriers waiting for `flush` are kept by the command buffer they go into, images and buffers in two lists: the direct storage thread records its command buffer next to the frame's, and one shared list would hand the barriers of one to the other. The states are constants of `VulkanImageState`: `UNDEFINED`, `COLOR_ATTACHMENT`, `DEPTH_ATTACHMENT`, `PRESENT`, `COPY_DESTINATION`.
- An image is registered with its state when it is made (`register_image`): `SwapchainImage::create` registers its image as `UNDEFINED`: the `UNDEFINED` layout with no access at `COLOR_ATTACHMENT_OUTPUT`. That is where the frame waits on the acquire semaphore, so the first transition happens after the image is acquired. `VulkanImage::destroy` calls `forget_image`. Registration is required: registering an image twice, or moving or forgetting an image that is not registered, panics.
- `transition_image(command_buffer, image, state)` works out the barrier from the image's current state to the requested one over the image's subresource range, keeps it in the command buffer until `flush(command_buffer)` and makes the requested state current. It keeps no barrier when the layout stays, neither side writes and the current access and stage already cover the requested ones. `flush` writes the command buffer's kept image and buffer barriers in one `vkCmdPipelineBarrier2`.
- A buffer is registered when it is made (`register_buffer`) and forgotten when it is destroyed (`forget_buffer`); the same panics hold. The tracker keeps its ranges with their states, `VulkanBufferRegionState`, which never overlap, as legacy `ResourceStateTracker` does. `transition_buffer(command_buffer, buffer, offset, size, state)` takes the ranges the requested one overlaps. When it overlaps none, it keeps a barrier from `NONE` over the whole of it. When neither side writes and every overlapped range is in a state that already covers the requested one, it does nothing. Otherwise each overlapped range gets a barrier from its state over the part it shares with the requested range, except where neither side writes and its state covers the requested one; the parts of the overlapped ranges outside the requested range stay as ranges of their own, and the requested range takes the requested state. A zero size does nothing.
- Buffer states are constants of `VulkanBufferState`: `COMPUTE_READ` and `COMPUTE_WRITE` are storage reads (and writes) at the compute shader stage, `GRAPHICS_READ` storage reads at the vertex and fragment shader stages, `INDIRECT_READ` indirect command reads at `DRAW_INDIRECT`, `INDEX_READ` index reads at `INDEX_INPUT`, `FILL` and `UPDATE` a transfer write at `CLEAR`: `vkCmdFillBuffer` and `vkCmdUpdateBuffer` are clear commands. Shaders reach buffers by address, which Vulkan counts as storage access.
- `COLOR_ATTACHMENT` is `COLOR_ATTACHMENT_OPTIMAL` with color attachment read and write at `COLOR_ATTACHMENT_OUTPUT`. `PRESENT` is `PRESENT_SRC_KHR` with no access at `COLOR_ATTACHMENT_OUTPUT`, so the transition after the next acquire also waits on the acquire semaphore. `COPY_DESTINATION` is `TRANSFER_DST_OPTIMAL` with transfer write at `COPY`. `DEPTH_ATTACHMENT` is `DEPTH_STENCIL_ATTACHMENT_OPTIMAL`, as legacy uses for depth, with depth-stencil attachment read and write at early and late fragment tests; a pass moves its depth image into it.
