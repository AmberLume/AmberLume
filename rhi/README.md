[← AmberLume](../README.md)

# rhi

The RHI: the traits every graphics API backend implements for the renderer. Targets are Vulkan, DX12, Metal and WebGPU; `vulkan_rhi` implements them now, others can be added as their own crates. No implementation and no API types here.

---

## Why

- **The renderer does not know Vulkan.** It works only through these traits. A new capability is added here first, then implemented in each backend, then used by `renderer`.
- **One trait per part, one object per trait.** The API itself, a card, the device on it, the render surface, the target, the target's image for a frame, an image, a buffer, direct storage for writes into GPU-only memory, the frame ring, a frame, a command buffer, a pass, a pipeline. Each part holds its own state and does its own work. Its whole lifecycle is in its trait (`create`, `reset`, `begin` and `end`, `destroy`); a card and a target image are handed out by the part they belong to; an image is either made by `Image::create` or handed out by a target.
- **Parts are tied by associated types.** `Rhi` names every part of its backend. A part accepts only the parts of the same backend, so a Metal frame cannot reach a Vulkan target. The renderer is `Renderer<R: Rhi>`; every call is static: no `dyn`, no casts.
- **Buffers and direct storage cross threads.** `Buffer` and `DirectStorage` are `Send + Sync`, and `Rhi` is `'static`: resource backends keep duplicates of them and write from the threads of a GPU store.
- **The renderer sees only the traits.** Inside a backend the parts know each other's concrete types: they read each other's fields and call each other's methods, as in wgpu-hal.
- **Errors say what can happen in that part.** A part that can fail has its own error type with only the cases it can produce; the frame ring and its frames share `FrameError`.
- **Build flags decide what is compiled, startup flags pick from it.** A build can carry several backends; each compiled backend is its own copy of the renderer.
- **One contract for every API.** What every API has and the renderer hands around is a part with its own trait: the device, the target, images, passes; buffers, pipelines and acceleration structures join the same way. What APIs do differently or not at all stays inside the backend: barriers, how data is uploaded, queues. A shader reaches a buffer by the address `Buffer::address` gives, carried in push constants; WebGPU has no buffer addresses, how its shaders reach buffers is decided with that backend. Where the API does it itself, as WebGPU tracks barriers, the backend leaves it to the API.
- **Barriers are the backend's work.** A command knows which resources it touches and how; the backend keeps their states and writes the barriers before the command. The contract has no barrier calls: barriers are a property of the API, not of the renderer.
- **The crate knows only itself, [`surface`](../surface/README.md), `math` and `bytemuck`.** It has its own format and settings types; where to draw comes as `&Surface`, the same for every backend; push constants come as any `Pod` value.

---

## How

```rust
let settings = RhiSettings { validation: Validation::OFF, frames_in_flight: 2, staging_size: 64 << 20 };
let rhi = R::create(settings)?;
let physical_device = Original::create(rhi.physical_devices()?.remove(0));
let device = Original::create(R::Device::create(&physical_device)?);
let direct_storage = R::DirectStorage::create(&device, settings)?;
let mut frame_ring = R::FrameRing::create(&device)?;
let render_surface = rhi.render_surface(&surface)?;
let mut target = R::Target::create(&device, render_surface, PresentSettings::default())?;
let pipeline = R::Pipeline::create(&device, description)?;

let frame = frame_ring.acquire(frame_number)?;
let Some(image) = target.acquire_next_image()? else { return Ok(()) };
frame.command_buffer().begin()?;
let attachment = ColorAttachment { image: image.image(), load: LoadOp::Clear(color), store: StoreOp::Store };
let pass = R::Pass::begin(frame.command_buffer(), &[attachment], None);
pass.set_viewport(frame.command_buffer(), Offset2D { x: 0, y: 0 }, image.image().size(), 0.0, 1.0);
pass.set_scissor(frame.command_buffer(), Offset2D { x: 0, y: 0 }, image.image().size());
pass.bind_pipeline(frame.command_buffer(), &pipeline);
pass.push_constants(frame.command_buffer(), &pipeline, &constants);
pass.bind_index_buffer(frame.command_buffer(), &indices, 0);
pass.draw_indexed(frame.command_buffer(), index_count, 1, 0, 0, 0);
pass.end(frame.command_buffer());
frame.submit(&image)?;
target.present(image)?;

frame_ring.destroy()?;
target.destroy()?;
pipeline.destroy();
direct_storage.destroy()?;
device.unwrap().destroy()?;
drop(physical_device.unwrap());
rhi.destroy();
```

### Parts

| Part | What it is | Comes from |
|---|---|---|
| `Rhi` | The API itself: instance, validation, settings | `Rhi::create(settings)` |
| `PhysicalDevice` | A card: its name, its kind, whether it can show frames on a render surface | `rhi.physical_devices()` |
| `Device` | The logical device on a card with its queues | `Device::create(&physical_device)` |
| `RenderSurface` | The API's own surface for one kind of `Surface`; its size is read with `size` and changed with `resize` | `rhi.render_surface(surface)`: the backend matches the `Surface` and builds the render surface of that kind |
| `Target` | Where frames are drawn and shown: a window through its render surface now, headless images later | `Target::create(&device, render_surface, settings)` |
| `TargetImage` | The target's image for one frame; it gives the image as `&Original<Image>`, and whoever keeps the image takes a `Duplicate` | `target.acquire_next_image()` |
| `Image` | An image that describes itself: its size and format. `Image::create` makes one with its own memory from an `ImageDescription`, `destroy` releases both | `Image::create(&device, description, label)`, `target_image.image()` |
| `Buffer` | A buffer that describes itself: its size and the address shaders reach it by (`address`). `Buffer::create` makes one with its own memory from a `BufferDescription`, `write` copies data into its memory the CPU sees at an offset, `copy` records into a command buffer a copy of its range into another buffer, `copy_to_image` a copy from an offset into one mip of an image, `destroy` releases both | `Buffer::create(&device, description, label)` |
| `DirectStorage` | Writes into `GpuOnly` buffers and into images: `write_buffer` takes the data and a buffer with an offset, `write_image` the data and one mip of an image; both return a `WriteToken` at once, the copy is made later; `wait(token)` blocks until it is done | `DirectStorage::create(&device, settings)` |
| `FrameRing` | Frames in flight: a slot per frame with its command buffer | `FrameRing::create(&device)` |
| `Frame` | One frame: its command buffer and its submission | `Frame::create(&device)` in the frame ring; the renderer takes it from `frame_ring.acquire(frame_number)` |
| `CommandBuffer` | The list of a frame's commands: `reset`, `begin` and `end` of its recording, other parts write into it in between; `acquire` resets it, the renderer begins it, `Frame::submit` ends it | `CommandBuffer::create(&device)` in the frame; the renderer takes it from `frame.command_buffer()` |
| `Pass` | One render pass into color images and an optional depth image; `begin` moves them into the states for drawing; between `begin` and `end` it records `set_viewport`, `set_scissor`, `bind_pipeline`, `push_constants`, `bind_index_buffer` and `draw_indexed` | `Pass::begin(command_buffer, colors, depth)` |
| `Pipeline` | A graphics pipeline built whole from a `PipelineDescription`: shader code per stage, attachment formats, rasterization, depth, multisampling, blending and the size of its push constants; `destroy` releases it | `Pipeline::create(&device, description)` |

- **The renderer picks the card once.** It takes one from `physical_devices` by its kind when it is created, without any surface. On attach it checks with `supports_surface` that the card can show frames on the render surface.
- **Frames and images are two queues.** `FrameRing::acquire(frame_number)` hands out the slot `frame_number mod frames_in_flight` once the GPU is done with it, its command buffer reset; the renderer begins it. `Target::acquire_next_image` takes the next image the target can show. They meet in `Frame::submit`, which waits until the image is free and marks it drawn; `Target::present` shows it.
- **The slot comes from the frame number.** The ring keeps no counter: the renderer gives it the number of the frame, which comes from the engine and never skips, and the slot is `frame_number mod frames_in_flight`. Whatever else is kept once per frame in flight takes its slot from the number the same way: when the ring hands out the slot, the GPU is done with everything of it.
- **A frame gets its timeline value only at `submit`.** A frame that was not submitted breaks nothing: its slot is reset when its turn comes again.
- **`None` from `acquire_next_image`:** the window is minimized or still being resized, the frame is skipped.
- **`resize` and `set_settings` only store.** The target is rebuilt in the next `acquire_next_image`, as after a suboptimal or out-of-date result; the first swapchain is built there too. Out-of-date on acquire skips the frame.
- **An acquired image goes through a pass, `submit` and `present`, in this order.** The pass moves it into the state for drawing, `submit` into the state for showing. The interface does not check the order: the API's validation does.
- **Commands move their resources, the backend writes the barriers.** A command knows what it touches and how: `Pass::begin` draws into its images, `Frame::submit` hands the target image over to be shown. The backend keeps the state of every resource and writes the barrier into the command buffer before the command. An API that tracks states itself writes nothing.
- **States belong to the device.** Resources are created from the device, so their states live there too: two renderers on two devices never share states. A resource gets its state when it is made; a new image is undefined.
- **`LoadOp` and `StoreOp` come with every attachment of a pass.** `Clear(value)` (a `ClearColor` for a color image, the depth as `f32` for a depth image), `Load` or `DontCare` for the old contents, `Store` or `DontCare` for the new ones. `Load` reads what an earlier pass of the same frame drew: a freshly acquired image is undefined.
- **A part made from another keeps a `Duplicate` of it.** `create` returns the part itself; whoever keeps it wraps it in an `Original` from `utils` and passes `&Original` to the parts made from it: the card to `Device::create`, the device to `Target`, `Image`, `Buffer`, `DirectStorage`, `FrameRing`, `Frame` and `CommandBuffer`. Cards and render surfaces keep a duplicate of the RHI's instance.
- **Parts are destroyed before the part they come from.** `unwrap` gives a part back for its `destroy` and panics while a duplicate of it is alive, naming each holder by its label and line; the RHI's `destroy` panics the same way while a card or a render surface lives. A card has no `destroy`: it is unwrapped and dropped after its device, and the cards not picked are dropped before the RHI.
- **The target owns its render surface.** `Target::destroy` destroys it, and so does a failed `Target::create`.
- **Present settings are preference lists.** The backend takes the first entry the target supports, none supported is `TargetError::Unsupported`. `PresentSettings::default()` holds the defaults; the backend has no defaults and no fallbacks of its own.
- **An image is passed as itself, `&Rhi::Image`, not by an id;** the backend keeps its state by that image.
- **`DirectStorage` writes into `GpuOnly` memory.** `write_buffer` and `write_image` take the data by value: a `Vec`, an array, an `Arc<[T]>`, a mapped file, whatever owns it. The backend copies it later through its staging buffer, so the caller makes no copy of its own. The buffer comes as `&Duplicate`, so whoever got a piece of a shared buffer writes into it; the image comes as `&Original`. Until the copy is done the backend keeps a duplicate of either, so it cannot be destroyed under the copy. A write never blocks and returns a `WriteToken` at once; `wait(token)` blocks until the copy is done and the duplicate is dropped. Data larger than the staging buffer is `DirectStorageError::ExceedsStaging`.
- **`write_image` writes one mip level whole,** every layer of it. The data is that level already in the image's format, tightly packed, layer after layer: its size is not checked against the level. The image needs `copy_destination` in its usage. It is left in the state for copying, and the frame moves it into the state it needs on first use.
- **Where a buffer's memory lives is said by its description.** `MemoryLocation` is `CpuToGpu` (data written by the CPU and read by the GPU), `GpuOnly` or `GpuToCpu` (read back). `Buffer::write` copies straight into memory the CPU sees; `GpuOnly` memory is written only through `DirectStorage`, and `Buffer::write` into it panics. `write` takes the buffer by `&`, as WebGPU's `writeBuffer` does: several parts of one buffer are written while others are held, each into its own range. A shader reaches the buffer by its address: `address` gives it, push constants carry it.
- **A pipeline is built before it is drawn with, and `create` blocks.** The caller reads the compiled shader code itself and hands it over in `PipelineStage`; there is no pipeline cache yet.
- **A pass draws into the images it was begun with.** The render area is the size of the first color image, or of the depth image when there are no colors; a pass with no images panics. `begin` sets no viewport and no scissor: `set_viewport` (an area and a depth range) and `set_scissor` (an area) are called before drawing, and each draw can have its own, as the interface needs.
- **Draw commands are methods of the pass,** so they exist only between `begin` and `end`. `push_constants` writes a `Pod` value from offset 0 into the range the pipeline was made with (`push_constants_size`); `bind_index_buffer` takes 32-bit indices from an offset in the buffer, as legacy does.

### Errors

| Type | Cases |
|---|---|
| `RhiError` | `Unavailable`, `Unsupported`, `OutOfMemory`, `Unexpected` |
| `PhysicalDeviceError` | `SurfaceLost`, `OutOfMemory`, `Unexpected` |
| `DeviceError` | `Unsupported`, `DeviceLost`, `OutOfMemory`, `Unexpected` |
| `RenderSurfaceError` | `Unsupported`, `WindowInUse`, `OutOfMemory`, `Unexpected` |
| `TargetError` | `Unsupported`, `SurfaceLost`, `DeviceLost`, `OutOfMemory`, `Unexpected` |
| `FrameError` | `DeviceLost`, `OutOfMemory`, `Unexpected` |
| `CommandBufferError` | `OutOfMemory`, `Unexpected` |
| `ImageError` | `OutOfMemory`, `Unexpected` |
| `BufferError` | `OutOfMemory`, `Unexpected` |
| `PipelineError` | `OutOfMemory`, `Unexpected` |
| `DirectStorageError` | `ExceedsStaging`, `DeviceLost`, `OutOfMemory`, `Unexpected` |

`Unexpected` carries what the API returned when it fits no other case.

### Types

```rust
RhiSettings { validation: Validation, frames_in_flight, staging_size }
Validation { api, synchronization, best_practices, gpu_assisted }
PhysicalDeviceKind { Discrete, Integrated, Virtual, Software, Other }
PresentSettings { formats: Vec<PresentFormat>, present_modes: Vec<PresentMode>, composite_alphas: Vec<CompositeAlpha>, image_count, usage: ImageUsage }
PresentFormat { format: Format, color_space: ColorSpace }
PresentMode { Fifo, Mailbox, Immediate }
CompositeAlpha { Opaque, PreMultiplied, PostMultiplied, Inherit }
Format { Bgra8UnormSrgb, Rgba8UnormSrgb, D32Float }
ColorSpace { SrgbNonlinear }
ImageUsage { color_attachment, depth_attachment, copy_destination }
ImageDescription { format: Format, extent, usage: ImageUsage, mip_levels, array_layers }
BufferUsage { storage, index, copy_source, copy_destination }
MemoryLocation { CpuToGpu, GpuOnly, GpuToCpu }
BufferDescription { size, usage: BufferUsage, location: MemoryLocation }
WriteToken { sequence }
LoadOp<T> { Clear(T), Load, DontCare }
ColorAttachment { image: &Image, load: LoadOp<ClearColor>, store: StoreOp }
DepthAttachment { image: &Image, load: LoadOp<f32>, store: StoreOp }
StoreOp { Store, DontCare }
ClearColor { red, green, blue, alpha }
PipelineDescription { label, stages: Vec<PipelineStage>, color_formats: Vec<Format>, depth_format: Option<Format>, view_mask, cull_mode: CullMode, polygon_mode: PolygonMode, front_face: FrontFace, primitive_topology: PrimitiveTopology, depth_bias_enable, depth_bias_constant_factor, depth_bias_slope_factor, depth_test, depth_write, depth_compare_op: CompareOp, msaa_samples: SampleCount, blend_enabled, color_blend: Option<BlendConfig>, alpha_blend: Option<BlendConfig>, color_write_mask: ColorWriteMask, push_constants_size }
PipelineStage { code: &'static [u8], fn_name, stage: ShaderStage }
ShaderStage { Vertex, Fragment }
CullMode { None, Front, Back }
PolygonMode { Fill, Line, Point }
FrontFace { CounterClockwise, Clockwise }
PrimitiveTopology { PointList, LineList, LineStrip, TriangleList, TriangleStrip }
CompareOp { Never, Less, Equal, LessOrEqual, Greater, NotEqual, GreaterOrEqual, Always }
SampleCount { One, Two, Four, Eight, Sixteen }
BlendConfig { blend_op: BlendOp, src_blend: BlendFactor, dst_blend: BlendFactor }
BlendOp { Add, Subtract, ReverseSubtract, Min, Max }
BlendFactor { Zero, One, SrcColor, OneMinusSrcColor, SrcAlpha, OneMinusSrcAlpha, DstColor, OneMinusDstColor, DstAlpha, OneMinusDstAlpha, SrcAlphaSaturated }
ColorWriteMask { red, green, blue, alpha }
```

- `Validation::OFF` turns everything off. Any flag turns API validation on. Each backend maps the flags to its own tools and ignores a flag its API has no tool for.
- `frames_in_flight` is how many frames are prepared ahead; the target's image count is how many drawn images can wait to be shown. More frames than free images do not go further: a frame waits on acquire.
- `staging_size` is the size in bytes of the buffer `DirectStorage` copies through; one write cannot be larger. A backend that writes without a staging buffer ignores it.
- `Format` names formats the way DXGI, Metal and WebGPU do. `Format`, `ColorSpace`, `ImageUsage` and `BufferUsage` hold only what is in use; `MemoryLocation` has all three places, two of them not used yet.
- `D32Float` is the depth format, for reverse-z as in legacy.
- `PipelineDescription` is legacy `PipelineConfig` field for field on the contract's types, with shader code in place of shader keys, plus `push_constants_size`: a pipeline has no binding layouts, only push constants.
- The pipeline enums hold the values every API has, as wgpu's do, without blend constants and dual-source blending: they need state the contract does not have.
- `PresentSettings::default()`: `Bgra8UnormSrgb`, then `Rgba8UnormSrgb`, both `SrgbNonlinear`; `Fifo`; `Opaque`, `Inherit`, `PreMultiplied`, `PostMultiplied`; 3 images; color attachment. `image_count` is clamped to what the target allows.
- `Extent2D { width, height }` comes from `math`: one size type for surfaces, targets and images, with `is_empty` (a zero side) and `clamp` between two extents. `Offset2D { x, y }` comes from there too: the corner of a viewport or a scissor area.

### On each API

| | Vulkan | DX12 | Metal | WebGPU |
|---|---|---|---|---|
| `Rhi` | instance, validation layer, debug messenger | DXGI factory, debug layer | no instance; validation from the Metal debug layer | `navigator.gpu`, `wgpu::Instance` natively; the API validates every call itself |
| `PhysicalDevice` | `VkPhysicalDevice` | `IDXGIAdapter` from `EnumAdapterByGpuPreference` | `MTLDevice` from `MTLCopyAllDevices` | `GPUAdapter` from `requestAdapter` |
| `Device` | `VkDevice`, queues, a timeline semaphore per queue | `ID3D12Device`, command queues, an `ID3D12Fence` per queue | the same `MTLDevice`, `MTLCommandQueue`, `MTLSharedEvent` | `GPUDevice` and its one `GPUQueue` |
| `RenderSurface` | `VkSurfaceKHR` | the HWND | `CAMetalLayer` | the canvas's `GPUCanvasContext`, `wgpu::Surface` natively |
| `Target` | `VkSwapchainKHR`, rebuilt from the old one | `IDXGISwapChain` from the factory and the direct queue, `ResizeBuffers` | the layer's `drawableSize` and `maximumDrawableCount` | the context set up with `configure`, again on resize |
| `acquire_next_image` | `vkAcquireNextImageKHR` with a binary semaphore | the frame latency waitable object, `GetCurrentBackBufferIndex` | `nextDrawable` | `getCurrentTexture` |
| `present` | `vkQueuePresentKHR` | `Present1` | the drawable presented by a command buffer after the frame's one | the browser shows the texture after the frame's task; `SurfaceTexture::present` natively |
| `Image` | `VkImage` and its `VkImageView`, memory from the allocator | `ID3D12Resource` and its render target view, a committed or placed resource | `MTLTexture` from the device or a heap | `GPUTexture` and its `GPUTextureView` |
| `Buffer` | `VkBuffer` with memory from the allocator, mapped when the CPU sees it; shaders reach it by its device address | `ID3D12Resource` in an upload, default or readback heap | `MTLBuffer` with a shared or private storage mode | `GPUBuffer` with its usage; mapped by `mapAsync` or written by `writeBuffer` |
| `Buffer::copy` | `vkCmdCopyBuffer` | `CopyBufferRegion` | `copyFromBuffer` of a blit encoder | `copyBufferToBuffer` of the command encoder |
| `Buffer::copy_to_image` | `vkCmdCopyBufferToImage` | `CopyTextureRegion` from a placed footprint | `copyFromBuffer` to a texture, of a blit encoder | `copyBufferToTexture` of the command encoder |
| `Buffer::address` | `vkGetBufferDeviceAddress`, read once at creation | `GetGPUVirtualAddress` | `gpuAddress` (Metal 3) | none: WebGPU has no buffer addresses |
| `DirectStorage` | a staging buffer, `vkCmdCopyBuffer` and `vkCmdCopyBufferToImage` on the transfer queue from its own thread; the queue's timeline for the GPU, a second timeline for finished writes | DirectStorage's `IDStorageQueue` with `EnqueueSignal` on a fence, or a copy queue with an upload heap | a shared buffer and a blit encoder | `GPUQueue.writeBuffer` and `writeTexture`, `onSubmittedWorkDone` |
| `FrameRing` | a command pool per slot, a wait on the timeline | a command allocator per slot, a wait on the fence | a command buffer per frame from the queue, a wait on the shared event | a command encoder per frame; nothing to wait on: the browser paces frames, `onSubmittedWorkDone` reports finished work |
| `Frame::submit` | `vkQueueSubmit2`: waits on the image, signals it drawn and the timeline | `ExecuteCommandLists`, `Signal` | `commit`, `encodeSignalEvent` | `GPUQueue.submit` |
| `Pass` | `vkCmdBeginRendering` with load and store ops | `BeginRenderPass` with beginning and ending access | a render command encoder from a render pass descriptor | `beginRenderPass` with `loadOp` and `storeOp` |
| Pass commands | `vkCmdSetViewport`, `vkCmdSetScissor`, `vkCmdBindPipeline`, `vkCmdPushConstants`, `vkCmdBindIndexBuffer`, `vkCmdDrawIndexed` | `RSSetViewports`, `RSSetScissorRects`, `SetPipelineState`, `SetGraphicsRoot32BitConstants`, `IASetIndexBuffer`, `DrawIndexedInstanced` | `setViewport`, `setScissorRect`, `setRenderPipelineState`, `setVertexBytes` and `setFragmentBytes`, `drawIndexedPrimitives` with the index buffer | `setViewport`, `setScissorRect`, `setPipeline`, push constants only natively in wgpu, `setIndexBuffer`, `drawIndexed` |
| `Pipeline` | `vkCreateGraphicsPipelines` with dynamic rendering formats and a layout of push constants only | `CreateGraphicsPipelineState` with a root signature of root constants | `MTLRenderPipelineState` and `MTLDepthStencilState` | `createRenderPipeline` |
| Barriers | `vkCmdPipelineBarrier2` with layouts, access and stages, written by the backend before the command that needs them | `ResourceBarrier` with resource states, or enhanced barriers with layout, access and sync | nothing for tracked resources: Metal tracks hazards itself; stage barriers on the encoder for untracked resources and in Metal 4 | nothing: WebGPU tracks resource usage itself |

MoltenVK runs the Vulkan backend on Metal through the portability extensions, which the backend enables when they are offered; a native Metal backend would be its own crate.
