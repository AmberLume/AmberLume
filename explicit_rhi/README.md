[← AmberLume](../README.md)

# explicit_rhi

The explicit RHI: the traits every low-level graphics API backend implements for the explicit renderer. Targets are Vulkan, DX12 and Metal; `vulkan_rhi` implements them now, others can be added as their own crates. No implementation and no API types here.

---

## Why

- **The explicit renderer does not know Vulkan.** It works only through these traits. A new capability is added here first, then implemented in each backend, then used by `explicit_render`.
- **One trait per part, one object per trait.** The API itself, a card, the device on it, the window, the target, the frame ring, a frame, a pass. Each part holds its own state and does its own work. A part is created by its own constructor from the part it needs.
- **Parts are tied by associated types.** `ExplicitRhi` names every part of its backend. A part accepts only the parts of the same backend, so a Metal frame cannot reach a Vulkan target. The renderer is `ExplicitRender<Rhi: ExplicitRhi>`; every call is static: no `dyn`, no casts.
- **The renderer sees only the traits.** Inside a backend the parts know each other's concrete types and talk through each other's methods, as in wgpu-hal.
- **Errors say what can happen in that part.** Each part has its own error type with only the cases that part can produce.
- **Build flags decide what is compiled, startup flags pick from it.** A build can carry several backends; each compiled backend is its own copy of the explicit renderer.
- **Explicit APIs only:** memory, synchronization, buffer addresses and bindless are ours to manage. Implicit APIs go to the implicit renderer.
- **The crate knows only itself.** It has its own window, format and settings types; the explicit renderer converts the `render` types into them.

---

## How

```rust
let rhi = Rhi::create(ExplicitRhiSettings { validation: Validation::OFF, frames_in_flight: 2 })?;
let surface = Rhi::Surface::create(&rhi, window)?;
let physical_devices = rhi.physical_devices()?;
let device = Rhi::Device::create(&physical_devices[0])?;
let mut target = Rhi::Target::create(&device, surface, PresentSettings::default())?;
let mut frame_ring = Rhi::FrameRing::create(&device)?;

let frame = frame_ring.acquire_next()?;
let Some(image) = target.acquire_next_image()? else { return Ok(()) };
let pass = Rhi::Pass::begin(frame.command_buffer(), image.image(), LoadOp::Clear(color), StoreOp::Store)?;
pass.end(frame.command_buffer());
frame.submit(&image)?;
target.present(image)?;
```

### Parts

| Part | What it is | Comes from |
|---|---|---|
| `ExplicitRhi` | The API itself: instance, validation, settings | `ExplicitRhi::create(settings)` |
| `PhysicalDevice` | A card: its name, its kind, whether it can show frames in a surface | `rhi.physical_devices()` |
| `Device` | The logical device on a card with its queues | `Device::create(&physical_device)` |
| `Surface` | The window as the API sees it, with its size | `Surface::create(&rhi, window)` |
| `Target` | Where frames are drawn and shown: a window through its surface now, headless images later | `Target::create(&device, surface, settings)` |
| `TargetImage` | The target's image for one frame | `target.acquire_next_image()` |
| `FrameRing` | Frames in flight: a slot per frame with its command buffer | `FrameRing::create(&device)` |
| `Frame` | One frame: its command buffer and its submission | `frame_ring.acquire_next()` |
| `CommandBuffer` | The list of a frame's commands; other parts write into it | `frame.command_buffer()` |
| `Pass` | One render pass into an image | `Pass::begin(command_buffer, image, load, store)` |

- **The renderer picks the card.** It takes one from `physical_devices` by its kind and by `supports_surface` for its window; the surface comes before the device for that.
- **Frames and images are two queues.** `FrameRing::acquire_next` hands out the slot `k mod frames_in_flight` once the GPU is done with it, its command buffer reset and begun. `Target::acquire_next_image` takes the next image the target can show. They meet in `Frame::submit`, which waits until the image is free and marks it drawn; `Target::present` shows it.
- **A frame gets its timeline value only at `submit`.** A frame that was not submitted breaks nothing: its slot is reset when its turn comes again.
- **`None` from `acquire_next_image`:** the window is minimized or still being resized, the frame is skipped.
- **`resize` and `set_settings` only store.** The target is rebuilt in the next `acquire_next_image`. Out-of-date rebuilds there even if nothing changed; a suboptimal image is shown, and the target is rebuilt in the next acquire if the picked config changed.
- **An acquired image is always presented.** If building the frame failed, the frame is still submitted and the image presented: `submit` closes a pass left open and sends what was recorded. A second acquire without a present is `TargetError::ImageNotPresented`.
- **`LoadOp` and `StoreOp` come with every pass.** `Clear(color)`, `Load` or `DontCare` for the old contents, `Store` or `DontCare` for the new ones. `Load` on a freshly acquired image is `PassError::UndefinedLoad`: its contents are undefined.
- **Parts are destroyed before the part they come from;** otherwise `destroy` is `InUse` and nothing is destroyed.
- **Present settings are preference lists.** The backend takes the first entry the target supports, none supported is `TargetError::Unsupported`. `PresentSettings::default()` holds the defaults; the backend has no defaults and no fallbacks of its own.
- Objects created later (buffers, images, pipelines) are typed handles: an index and a generation. The data lives in the backend's own tables.

### Errors

| Type | Cases |
|---|---|
| `ExplicitRhiError` | `Unavailable`, `Unsupported`, `InUse`, `OutOfMemory`, `Unexpected` |
| `PhysicalDeviceError` | `SurfaceLost`, `OutOfMemory`, `Unexpected` |
| `DeviceError` | `Unsupported`, `InUse`, `DeviceLost`, `OutOfMemory`, `Unexpected` |
| `SurfaceError` | `Unsupported`, `WindowInUse`, `OutOfMemory`, `Unexpected` |
| `TargetError` | `Unsupported`, `ImageNotPresented`, `SurfaceLost`, `DeviceLost`, `OutOfMemory`, `Unexpected` |
| `FrameError` | `DeviceLost`, `OutOfMemory`, `Unexpected` |
| `PassError` | `AlreadyOpen`, `UndefinedLoad` |

`Unexpected` carries what the API returned when it fits no other case.

### Types

```rust
ExplicitRhiSettings { validation: Validation, frames_in_flight }
Validation { api, synchronization, best_practices, gpu_assisted }
PhysicalDeviceKind { Discrete, Integrated, Virtual, Software, Other }
Window { display, window, size: WindowSize }
WindowSize { width, height }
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
- `Window` carries the raw handles from `raw-window-handle`. The platform keeps the window alive while its surface lives.

### On each API

| | Vulkan | DX12 | Metal |
|---|---|---|---|
| `ExplicitRhi` | instance, validation layer, debug messenger | DXGI factory, debug layer | no instance; validation from the Metal debug layer |
| `PhysicalDevice` | `VkPhysicalDevice` | `IDXGIAdapter` from `EnumAdapterByGpuPreference` | `MTLDevice` from `MTLCopyAllDevices` |
| `Device` | `VkDevice`, queues, a timeline semaphore per queue | `ID3D12Device`, command queues, an `ID3D12Fence` per queue | the same `MTLDevice`, `MTLCommandQueue`, `MTLSharedEvent` |
| `Surface` | `VkSurfaceKHR` | the HWND | `CAMetalLayer` |
| `Target` | `VkSwapchainKHR`, rebuilt from the old one | `IDXGISwapChain` from the factory and the direct queue, `ResizeBuffers` | the layer's `drawableSize` and `maximumDrawableCount` |
| `acquire_next_image` | `vkAcquireNextImageKHR` with a binary semaphore | the frame latency waitable object, `GetCurrentBackBufferIndex` | `nextDrawable` |
| `present` | `vkQueuePresentKHR` | `Present1` | the drawable presented by a command buffer after the frame's one |
| `FrameRing` | a command pool per slot, a wait on the timeline | a command allocator per slot, a wait on the fence | a command buffer per frame from the queue, a wait on the shared event |
| `Frame::submit` | `vkQueueSubmit2`: waits on the image, signals it drawn and the timeline | `ExecuteCommandLists`, `Signal` | `commit`, `encodeSignalEvent` |
| `Pass` | `vkCmdBeginRendering` with load and store ops | `BeginRenderPass` with beginning and ending access | a render command encoder from a render pass descriptor |
| Image transitions | image barriers | resource barriers | none: Metal tracks hazards itself |

MoltenVK runs the Vulkan backend on Metal; a native Metal backend would be its own crate.
