[← AmberLume](../README.md)

# explicit_rhi

The explicit RHI: the traits every low-level graphics API backend implements for the explicit renderer. Targets are Vulkan, DX12 and Metal; `vulkan_rhi` implements them now, others can be added as their own crates. No implementation and no API types here.

---

## Why

- **The explicit renderer does not know Vulkan.** It works only through these traits. A new capability is added here first, then implemented in each backend, then used by `explicit_render`.
- **One trait per part, one object per trait.** The API itself, a card, the device on it, the render surface, the target, the target's image for a frame, an image, the resource state tracker, the frame ring, a frame, a command buffer, a pass. Each part holds its own state and does its own work. Its whole lifecycle is in its trait (`create`, `reset`, `begin` and `end`, `destroy`); a card, a target image and an image are handed out by the part they belong to.
- **Parts are tied by associated types.** `ExplicitRhi` names every part of its backend. A part accepts only the parts of the same backend, so a Metal frame cannot reach a Vulkan target. The renderer is `ExplicitRender<Rhi: ExplicitRhi>`; every call is static: no `dyn`, no casts.
- **The renderer sees only the traits.** Inside a backend the parts know each other's concrete types: they read each other's fields and call each other's methods, as in wgpu-hal.
- **Errors say what can happen in that part.** A part that can fail has its own error type with only the cases it can produce; the frame ring and its frames share `FrameError`.
- **Build flags decide what is compiled, startup flags pick from it.** A build can carry several backends; each compiled backend is its own copy of the explicit renderer.
- **Explicit APIs only:** memory, synchronization, buffer addresses and bindless are ours to manage. Implicit APIs go to the implicit renderer.
- **The crate knows only itself, [`surface`](../surface/README.md) and `math`.** It has its own format and settings types; where to draw comes as `&Surface`, the same for every backend.

---

## How

```rust
let rhi = Rhi::create(ExplicitRhiSettings { validation: Validation::OFF, frames_in_flight: 2 })?;
let physical_device = Original::create(rhi.physical_devices()?.remove(0));
let device = Original::create(Rhi::Device::create(&physical_device)?);
let tracker = device.resource_state_tracker();
let mut frame_ring = Rhi::FrameRing::create(&device)?;
let render_surface = rhi.render_surface(&surface)?;
let mut target = Rhi::Target::create(&device, render_surface, PresentSettings::default())?;

let frame = frame_ring.acquire_next()?;
let Some(image) = target.acquire_next_image()? else { return Ok(()) };
frame.command_buffer().begin()?;
tracker.transition(image.image(), ImageState::ColorAttachment);
tracker.flush(frame.command_buffer());
let pass = Rhi::Pass::begin(frame.command_buffer(), image.image(), LoadOp::Clear(color), StoreOp::Store);
pass.end(frame.command_buffer());
tracker.transition(image.image(), ImageState::Present);
tracker.flush(frame.command_buffer());
frame.submit(&image)?;
target.present(image)?;

frame_ring.destroy()?;
target.destroy()?;
device.unwrap().destroy()?;
drop(physical_device.unwrap());
rhi.destroy();
```

### Parts

| Part | What it is | Comes from |
|---|---|---|
| `ExplicitRhi` | The API itself: instance, validation, settings | `ExplicitRhi::create(settings)` |
| `PhysicalDevice` | A card: its name, its kind, whether it can show frames on a render surface | `rhi.physical_devices()` |
| `Device` | The logical device on a card with its queues | `Device::create(&physical_device)` |
| `ResourceStateTracker` | The current state of every resource of the device: registers a resource with its state, takes the wanted state, works out the transition, writes the barriers into a command buffer, forgets a destroyed resource | `ResourceStateTracker::create()` in the device; the renderer takes it from `device.resource_state_tracker()` |
| `RenderSurface` | The API's own surface for one kind of `Surface`; its size changes with `resize` | `rhi.render_surface(surface)`: the backend matches the `Surface` and builds the render surface of that kind |
| `Target` | Where frames are drawn and shown: a window through its render surface now, headless images later | `Target::create(&device, render_surface, settings)` |
| `TargetImage` | The target's image for one frame | `target.acquire_next_image()` |
| `Image` | An image that describes itself: its size and format | `target_image.image()` |
| `FrameRing` | Frames in flight: a slot per frame with its command buffer | `FrameRing::create(&device)` |
| `Frame` | One frame: its command buffer and its submission | `Frame::create(&device)` in the frame ring; the renderer takes it from `frame_ring.acquire_next()` |
| `CommandBuffer` | The list of a frame's commands: `reset`, `begin` and `end` of its recording, other parts write into it in between; `acquire_next` resets it, the renderer begins it, `Frame::submit` ends it | `CommandBuffer::create(&device)` in the frame; the renderer takes it from `frame.command_buffer()` |
| `Pass` | One render pass into an image | `Pass::begin(command_buffer, image, load, store)` |

- **The renderer picks the card once.** It takes one from `physical_devices` by its kind when it is created, without any surface. On attach it checks with `supports_surface` that the card can show frames on the render surface.
- **Frames and images are two queues.** `FrameRing::acquire_next` hands out the slot `k mod frames_in_flight` once the GPU is done with it, its command buffer reset; the renderer begins it. `Target::acquire_next_image` takes the next image the target can show. They meet in `Frame::submit`, which waits until the image is free and marks it drawn; `Target::present` shows it.
- **A frame gets its timeline value only at `submit`.** A frame that was not submitted breaks nothing: its slot is reset when its turn comes again.
- **`None` from `acquire_next_image`:** the window is minimized or still being resized, the frame is skipped.
- **`resize` and `set_settings` only store.** The target is rebuilt in the next `acquire_next_image`, as after a suboptimal or out-of-date result; the first swapchain is built there too. Out-of-date on acquire skips the frame.
- **An acquired image goes through a pass, `submit` and `present`, in this order.** Before its pass it is moved to `ColorAttachment`, before `submit` to `Present`; the pass and `submit` move nothing. The interface does not check it: the API's validation does.
- **States are requested, the tracker writes the barriers.** `transition(image, state)` stores the wanted state; requests for one image before a `flush` merge into the last one. `flush(command_buffer)` writes everything pending as one barrier into that command buffer: nothing for a read state the image is already in, a barrier for a write state requested again (`ColorAttachment`: the next pass waits for the previous one), a transition otherwise. `flush` takes every pending request, so whoever knows the command boundaries (the graph, before each node) requests and flushes, then records.
- **The tracker belongs to the device.** Resources are created from the device, so their states live there too: two renderers on two devices never share states. A resource is registered with its state when it is made; a new image is `Undefined`.
- **`LoadOp` and `StoreOp` come with every pass.** `Clear(color)`, `Load` or `DontCare` for the old contents, `Store` or `DontCare` for the new ones. `Load` reads what an earlier pass of the same frame drew: a freshly acquired image is undefined.
- **A part made from another keeps a `Duplicate` of it.** `create` returns the part itself; whoever keeps it wraps it in an `Original` from `utils` and passes `&Original` to the parts made from it: the card to `Device::create`, the device to `Target`, `FrameRing`, `Frame` and `CommandBuffer`. Cards and render surfaces keep a duplicate of the RHI's instance.
- **Parts are destroyed before the part they come from.** `unwrap` gives a part back for its `destroy` and panics while a duplicate of it is alive, naming each holder by its label and line; the RHI's `destroy` panics the same way while a card or a render surface lives. A card has no `destroy`: it is unwrapped and dropped after its device, and the cards not picked are dropped before the RHI.
- **The target owns its render surface.** `Target::destroy` destroys it, and so does a failed `Target::create`.
- **Present settings are preference lists.** The backend takes the first entry the target supports, none supported is `TargetError::Unsupported`. `PresentSettings::default()` holds the defaults; the backend has no defaults and no fallbacks of its own.
- **An image is passed as itself, `&Rhi::Image`, not by an id;** the tracker keeps its state by that image.

### Errors

| Type | Cases |
|---|---|
| `ExplicitRhiError` | `Unavailable`, `Unsupported`, `OutOfMemory`, `Unexpected` |
| `PhysicalDeviceError` | `SurfaceLost`, `OutOfMemory`, `Unexpected` |
| `DeviceError` | `Unsupported`, `DeviceLost`, `OutOfMemory`, `Unexpected` |
| `RenderSurfaceError` | `Unsupported`, `WindowInUse`, `OutOfMemory`, `Unexpected` |
| `TargetError` | `Unsupported`, `SurfaceLost`, `DeviceLost`, `OutOfMemory`, `Unexpected` |
| `FrameError` | `DeviceLost`, `OutOfMemory`, `Unexpected` |
| `CommandBufferError` | `OutOfMemory`, `Unexpected` |

`Unexpected` carries what the API returned when it fits no other case.

### Types

```rust
ExplicitRhiSettings { validation: Validation, frames_in_flight }
Validation { api, synchronization, best_practices, gpu_assisted }
PhysicalDeviceKind { Discrete, Integrated, Virtual, Software, Other }
ImageState { Undefined, ColorAttachment, Present }
PresentSettings { formats: Vec<PresentFormat>, present_modes: Vec<PresentMode>, composite_alphas: Vec<CompositeAlpha>, image_count, usage: ImageUsage }
PresentFormat { format: Format, color_space: ColorSpace }
PresentMode { Fifo, Mailbox, Immediate }
CompositeAlpha { Opaque, PreMultiplied, PostMultiplied, Inherit }
Format { Bgra8UnormSrgb, Rgba8UnormSrgb }
ColorSpace { SrgbNonlinear }
ImageUsage { color_attachment }
LoadOp { Clear(ClearColor), Load, DontCare }
StoreOp { Store, DontCare }
ClearColor { red, green, blue, alpha }
```

- `Validation::OFF` turns everything off. Any flag turns API validation on. Each backend maps the flags to its own tools and ignores a flag its API has no tool for.
- `frames_in_flight` is how many frames are prepared ahead; the target's image count is how many drawn images can wait to be shown. More frames than free images do not go further: a frame waits on acquire.
- `Format` names formats the way DXGI, Metal and WebGPU do. `Format`, `ColorSpace` and `ImageUsage` hold only what is in use.
- `PresentSettings::default()`: `Bgra8UnormSrgb`, then `Rgba8UnormSrgb`, both `SrgbNonlinear`; `Fifo`; `Opaque`, `Inherit`, `PreMultiplied`, `PostMultiplied`; 3 images; color attachment. `image_count` is clamped to what the target allows.
- `Extent2D { width, height }` comes from `math`: one size type for surfaces, targets and images, with `is_empty` (a zero side) and `clamp` between two extents.

### On each API

| | Vulkan | DX12 | Metal |
|---|---|---|---|
| `ExplicitRhi` | instance, validation layer, debug messenger | DXGI factory, debug layer | no instance; validation from the Metal debug layer |
| `PhysicalDevice` | `VkPhysicalDevice` | `IDXGIAdapter` from `EnumAdapterByGpuPreference` | `MTLDevice` from `MTLCopyAllDevices` |
| `Device` | `VkDevice`, queues, a timeline semaphore per queue | `ID3D12Device`, command queues, an `ID3D12Fence` per queue | the same `MTLDevice`, `MTLCommandQueue`, `MTLSharedEvent` |
| `RenderSurface` | `VkSurfaceKHR` | the HWND | `CAMetalLayer` |
| `Target` | `VkSwapchainKHR`, rebuilt from the old one | `IDXGISwapChain` from the factory and the direct queue, `ResizeBuffers` | the layer's `drawableSize` and `maximumDrawableCount` |
| `acquire_next_image` | `vkAcquireNextImageKHR` with a binary semaphore | the frame latency waitable object, `GetCurrentBackBufferIndex` | `nextDrawable` |
| `present` | `vkQueuePresentKHR` | `Present1` | the drawable presented by a command buffer after the frame's one |
| `Image` | `VkImage` and its `VkImageView` | `ID3D12Resource` and its render target view | `MTLTexture` |
| `FrameRing` | a command pool per slot, a wait on the timeline | a command allocator per slot, a wait on the fence | a command buffer per frame from the queue, a wait on the shared event |
| `Frame::submit` | `vkQueueSubmit2`: waits on the image, signals it drawn and the timeline | `ExecuteCommandLists`, `Signal` | `commit`, `encodeSignalEvent` |
| `Pass` | `vkCmdBeginRendering` with load and store ops | `BeginRenderPass` with beginning and ending access | a render command encoder from a render pass descriptor |
| `ResourceStateTracker` | `vkCmdPipelineBarrier2` with layouts, access and stages | `ResourceBarrier` with resource states, or enhanced barriers with layout, access and sync | nothing for tracked resources: Metal tracks hazards itself; stage barriers on the encoder for untracked resources and in Metal 4 |

MoltenVK runs the Vulkan backend on Metal only with the portability extensions, which the backend does not enable; a native Metal backend would be its own crate.
