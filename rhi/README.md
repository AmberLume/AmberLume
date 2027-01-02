[← AmberLume](../README.md)

# rhi

The RHI: the traits every graphics API backend implements for the renderer. Targets are Vulkan, DX12, Metal and WebGPU; `vulkan_rhi` implements them now, others can be added as their own crates. No implementation and no API types here.

---

## Why

- **The renderer does not know Vulkan.** It works only through these traits. A new capability is added here first, then implemented in each backend, then used by `renderer`.
- **One trait per part, one object per trait.** The API itself, a card, the device on it, the render surface, the target, the target's image for a frame, an image, a sampler, a buffer, direct storage for writes into GPU-only memory, atomic writes for the few bytes a frame must see whole, the bindless set of image and sampler descriptors, the frame ring, a frame, a command buffer, a pass, a pipeline, a compute pass, a compute pipeline, a pool of time marks. Each part holds its own state and does its own work. Its whole lifecycle is in its trait (`create`, `reset`, `begin` and `end`, `destroy`); a card and a target image are handed out by the part they belong to; an image is either made by `Image::create` or handed out by a target.
- **Parts are tied by associated types.** `Rhi` names every part of its backend. A part accepts only the parts of the same backend, so a Metal frame cannot reach a Vulkan target. The renderer is `Renderer<R: Rhi>`; every call is static: no `dyn`, no casts.
- **Devices, images, buffers, samplers, direct storage, atomic writes and bindless cross threads.** `Device`, `Image`, `Buffer`, `Sampler`, `DirectStorage`, `AtomicWrites` and `Bindless` are `Send + Sync`, and `Rhi` is `'static`: resource backends keep duplicates of them and write from the threads of a GPU store; the texture backend creates its images there.
- **The renderer sees only the traits.** Inside a backend the parts know each other's concrete types: they read each other's fields and call each other's methods, as in wgpu-hal.
- **Errors say what can happen in that part.** A part that can fail has its own error type with only the cases it can produce; the frame ring and its frames share `FrameError`, atomic writes use `DirectStorageError`.
- **Build flags decide what is compiled, startup flags pick from it.** A build can carry several backends; each compiled backend is its own copy of the renderer.
- **One contract for every API.** What every API has and the renderer hands around is a part with its own trait: the device, the target, images, passes; buffers, pipelines and acceleration structures join the same way. What APIs do differently or not at all stays inside the backend: barriers, how data is uploaded, queues. A shader reaches a buffer by the address `Buffer::address` gives, and an image or a sampler by its index in the bindless arrays; both are carried in push constants. WebGPU has neither buffer addresses nor bindless arrays, so how its shaders reach resources is decided with that backend. Where the API does it itself, as WebGPU tracks barriers, the backend leaves it to the API.
- **Barriers are the backend's work.** A command knows which resources it touches and how; the backend keeps their states and writes the barriers before the command. The contract has no barrier calls: barriers are a property of the API, not of the renderer. Shaders reach buffers by address, so no command can see which buffers a dispatch or a draw uses: the push constants that carry the addresses say it, `push_constants` states every buffer in them; a buffer the draw reads itself, as indirect commands or indices, the caller states with `Buffer::access`, a separate command that states how the next commands use a range of the buffer. The backend decides the barriers from both. Images in shaders are reached by index the same way, so they are stated with `Image::access` or `Image::access_mip`.
- **The crate knows only itself, [`surface`](../surface/README.md) and `math`.** It has its own format and settings types; where to draw comes as `&Surface`, the same for every backend; push constants come as a `PushConstants` value, a type the builder generates from the shader's Slang.

---

## How

```rust
let bindless = BindlessLimits { samplers: 64, sampled_images: 4096, storage_images: 512 };
let settings = RhiSettings { validation: Validation::OFF, frames_in_flight: 2, staging_size: 16 << 20, bindless };
let rhi = R::create(settings)?;
let physical_device = Original::create(rhi.physical_devices()?.remove(0));
let device = Original::create(R::Device::create(&physical_device, settings)?);
let bindless = R::Bindless::create(&device)?;
let direct_storage = R::DirectStorage::create(&device, settings)?;
let atomic_writes = R::AtomicWrites::create(&device)?;
let mut frame_ring = R::FrameRing::create(&device)?;
let render_surface = rhi.render_surface(&surface)?;
let mut target = R::Target::create(&device, render_surface, PresentSettings::default())?;
let pipeline = R::Pipeline::create(&device, description)?;
let sampler = R::Sampler::create(&device, sampler_description, "linear repeat")?;
bindless.bind_sampler(&sampler, SamplerIndex { index: 0 });
bindless.bind_sampled(&texture, SampledImageIndex { index: 0 });

let frame = frame_ring.acquire(frame_number)?;
let Some(image) = target.acquire_next_image()? else { return Ok(()) };
frame.command_buffer().begin()?;
bindless.bind(frame.command_buffer());
atomic_writes.flush(frame.command_buffer());
texture.access(frame.command_buffer(), ImageAccess::GraphicsRead);
let attachment = ColorAttachment { layer: &image.image().layers()[0], load: LoadOp::Clear(color), store: StoreOp::Store };
let pass = R::Pass::create();
pass.push_constants(frame.command_buffer(), &constants);
pass.begin(frame.command_buffer(), &[attachment], None);
pass.set_viewport(frame.command_buffer(), Offset2D { x: 0, y: 0 }, image.image().size(), 0.0, 1.0);
pass.set_scissor(frame.command_buffer(), Offset2D { x: 0, y: 0 }, image.image().size());
pass.bind_pipeline(frame.command_buffer(), &pipeline);
pass.bind_index_buffer(frame.command_buffer(), &indices, 0);
pass.draw_indexed(frame.command_buffer(), index_count, 1, 0, 0, 0);
pass.end(frame.command_buffer());

commands.fill(frame.command_buffer(), 0, commands.size(), 0);
count.fill(frame.command_buffer(), 0, 4, 0);
let compute = R::ComputePass::create();
compute.begin(frame.command_buffer());
compute.bind_pipeline(frame.command_buffer(), &compute_pipeline);
compute.push_constants(frame.command_buffer(), &compute_constants);
compute.dispatch(frame.command_buffer(), groups, 1, 1);
compute.end(frame.command_buffer());
commands.access(frame.command_buffer(), 0, commands.size(), BufferAccess::IndirectRead);
count.access(frame.command_buffer(), 0, 4, BufferAccess::IndirectRead);
let pass = R::Pass::create();
pass.begin(frame.command_buffer(), &[attachment], None);
pass.draw_indexed_indirect_count(frame.command_buffer(), &commands, 0, &count, 0, max_draw_count);
pass.end(frame.command_buffer());
frame.submit(&image)?;
target.present(image)?;

frame_ring.destroy()?;
target.destroy()?;
pipeline.destroy();
sampler.destroy();
bindless.destroy();
atomic_writes.destroy();
direct_storage.destroy()?;
device.unwrap().destroy()?;
drop(physical_device.unwrap());
rhi.destroy();
```

### Parts

| Part | What it is | Comes from |
|---|---|---|
| `Rhi` | The API itself: instance, validation, settings | `Rhi::create(settings)` |
| `PhysicalDevice` | A card: its name, its kind, whether it can show frames on a render surface, whether it stops indirect draws at a count the GPU wrote (`supports_draw_indirect_count`) | `rhi.physical_devices()` |
| `Device` | The logical device on a card with its queues and the one pipeline layout every pipeline uses: the bindless set and 128 bytes of push constants | `Device::create(&physical_device, settings)` |
| `RenderSurface` | The API's own surface for one kind of `Surface`; its size is read with `size` and changed with `resize` | `rhi.render_surface(surface)`: the backend matches the `Surface` and builds the render surface of that kind |
| `Target` | Where frames are drawn and shown: a window through its render surface now, headless images later | `Target::create(&device, render_surface, settings)` |
| `TargetImage` | The target's image for one frame; it gives the image as `&Original<Image>`, and whoever keeps the image takes a `Duplicate` | `target.acquire_next_image()` |
| `Image` | An image that describes itself: its size and format, and holds its layers. `Image::create` makes one with its own memory from an `ImageDescription`, and the layers with it, as many as the description's `array_layers`; `layers()` gives them; `access` and `access_mip` state how the next commands use all its mips or one, `destroy` releases the layers and the image | `Image::create(&device, description, label)` with a duplicate of the device, `target_image.image()` |
| `Sampler` | How a shader samples an image, built from a `SamplerDescription`; `destroy` releases it | `Sampler::create(&device, description, label)` |
| `Buffer` | A buffer that describes itself: its size and the address shaders reach it by (`address`). `Buffer::create` makes one with its own memory from a `BufferDescription`, `write` copies bytes into its memory the CPU sees at an offset, `read` gives a range of that memory as bytes, by reference, `copy` records into a command buffer a copy of its range into another buffer, `copy_to_image` a copy from an offset into rows of one mip of an image, every layer, `fill` records a 32-bit value into a range, `access` states how the next commands use a range of it, `destroy` releases both | `Buffer::create(&device, description, label)` |
| `DirectStorage` | Writes into `GpuOnly` buffers and into images: `write_buffer` takes the data and a buffer with an offset, `write_image` the data and one mip of an image; both return a `WriteToken` at once, the copy is made later; `wait(token)` blocks until it is done | `DirectStorage::create(&device, settings)` |
| `AtomicWrites` | Puts small writes into buffers into a frame: `write_buffer` takes the data and a buffer with an offset from any thread and queues it; `flush` records everything queued into the frame's command buffer | `AtomicWrites::create(&device)` |
| `Bindless` | The one set of descriptors shaders reach images and samplers through: `bind_sampled`, `bind_sampled_mip`, `bind_storage` and `bind_sampler` write a descriptor at the index they are given, `bind` binds the set to a command buffer | `Bindless::create(&device)` |
| `FrameRing` | Frames in flight: a slot per frame with its command buffer | `FrameRing::create(&device)` |
| `Frame` | One frame: its command buffer and its submission | `Frame::create(&device)` in the frame ring; the renderer takes it from `frame_ring.acquire(frame_number)` |
| `CommandBuffer` | The list of a frame's commands: `reset`, `begin` and `end` of its recording, other parts write into it in between; `acquire` resets it, the renderer begins it, `Frame::submit` ends it | `CommandBuffer::create(&device)` in the frame; the renderer takes it from `frame.command_buffer()` |
| `Pass` | One render pass into color images and an optional depth image; `create` makes it, `push_constants` before `begin` states the buffers in the push constants and pushes them; `begin` moves the images into the states for drawing; between `begin` and `end` it records `set_viewport`, `set_scissor`, `bind_pipeline`, `bind_index_buffer`, `draw`, `draw_indexed` and `draw_indexed_indirect_count` | `Pass::create()` |
| `Pipeline` | A graphics pipeline built whole from a `PipelineDescription`: shader code per stage, attachment formats, rasterization, depth, multisampling and blending, on the device's layout; `destroy` releases it | `Pipeline::create(&device, description)` |
| `ComputePass` | Compute work; `create` makes it; between `begin` and `end` it records `bind_pipeline`, `push_constants`, which also states the buffers in the push constants, and `dispatch` | `ComputePass::create()` |
| `ComputePipeline` | A compute pipeline built from a `ComputePipelineDescription`: the shader code, its entry point and its specialization constants, on the device's layout; `destroy` releases it | `ComputePipeline::create(&device, description)` |
| `TimelineScope` | A scope of time marks of a fixed size: `reset` makes them writable again, `write` takes the next one and remembers where its result goes, a field of a record lying in a buffer, `copy` writes every mark into its place, `free` tells how many marks can still be written, `milliseconds` turns a mark's result into milliseconds, `destroy` releases the scope | `TimelineScope::create(&device, capacity, label)` |
| `PushConstants` | What a shader's push constants carry: `access` states how the shader uses every buffer in them, `data` gives their bytes | The builder generates a type per shader from its Slang: `MainPushConstants { camera, … }` |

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
- **A part made from another keeps a `Duplicate` of it.** `create` returns the part itself; whoever keeps it wraps it in an `Original` from `utils` and passes `&Original` to the parts made from it: the card to `Device::create`, the device to `Target`, `Sampler`, `Buffer`, `DirectStorage`, `AtomicWrites`, `Bindless`, `FrameRing`, `Frame` and `CommandBuffer`. `Image::create` takes the device as `&Duplicate`: images are made while the renderer runs, by parts that keep a duplicate of the device, the image scope of the graph and the texture backend on the threads of its GPU store. Cards and render surfaces keep a duplicate of the RHI's instance.
- **Parts are destroyed before the part they come from.** `unwrap` gives a part back for its `destroy` and panics while a duplicate of it is alive, naming each holder by its label and line; the RHI's `destroy` panics the same way while a card or a render surface lives. A card has no `destroy`: it is unwrapped and dropped after its device, and the cards not picked are dropped before the RHI.
- **The target owns its render surface.** `Target::destroy` destroys it, and so does a failed `Target::create`.
- **Present settings are preference lists.** The backend takes the first entry the target supports, none supported is `TargetError::Unsupported`. `PresentSettings::default()` holds the defaults; the backend has no defaults and no fallbacks of its own.
- **An image is passed as itself, `&Rhi::Image`, not by an id;** the backend keeps its state by that image.
- **`DirectStorage` writes into `GpuOnly` memory.** `write_buffer` and `write_image` take the data as bytes, by value: a `Vec<u8>`, an array, an `Arc<[u8]>`, a slice of a mapped file, whatever owns them. Typed data is turned into bytes by the caller with `bytemuck`, as for wgpu's `write_buffer`; a write is then cut at any byte. The backend copies it later through its staging buffer, so the caller makes no copy of its own. The buffer comes as `&Duplicate`, so whoever got a piece of a shared buffer writes into it; the image comes as `&Original`. Until the copy is done the backend keeps a duplicate of either, so it cannot be destroyed under the copy. A write never blocks and returns a `WriteToken` at once; `wait(token)` blocks until the copy is done and the duplicate is dropped. A write has no size limit and cannot fail: data larger than what is left of the staging buffer is copied in pieces, the staging buffer is sent as a batch when it is full and the write goes on in the next one, and the token is done with the batch of its last piece.
- **`write_image` writes one mip level whole,** every layer of it. The data is that level already in the image's format, tightly packed, layer after layer. The backend reads as many bytes as the level takes: shorter data panics, the rest of longer data is not read. An image is cut into pieces by whole rows of blocks, the same rows of every layer in one piece, so one such row of every layer must fit the staging buffer. The image needs `upload` in its usage. Right after the copy of the mip's last piece the backend moves the mip, on its own queue, into the state for reading by shaders, so a texture that shaders reach through the bindless set needs no barrier in a frame.
- **`AtomicWrites` changes what a frame reads between two frames.** Some data must change all at once, never in the middle of a frame: the record that points a mesh at its uploaded data, an index switched to a new resource. Direct storage copies on its own queue and knows no frames, so such a write goes through atomic writes. `write_buffer` takes the data by value, as direct storage does, and a buffer with an offset, from any thread, and only queues it: there is no token and nothing to wait for. A write has no size limit and cannot fail, as in direct storage. `flush(command_buffer)` records everything queued, in order, into the frame's command buffer before the frame's own commands; a write queued after it goes into the next frame. It is for a few bytes, a record or a table, not for images or bulk data. The destination needs `copy_destination`; the offset and the size are multiples of 4. The write states itself to the barriers; readers state their reads with `access`.
- **Where a buffer's memory lives is said by its description.** `MemoryLocation` is `CpuToGpu` (data written by the CPU and read by the GPU), `GpuOnly` or `GpuToCpu` (read back). `Buffer::write` copies bytes straight into memory the CPU sees, and typed data is turned into bytes by the caller, as for direct storage; `GpuOnly` memory is written only through `DirectStorage`, and `Buffer::write` into it panics. `write` takes the buffer by `&`, as WebGPU's `writeBuffer` does: several parts of one buffer are written while others are held, each into its own range. A shader reaches the buffer by its address: `address` gives it, push constants carry it.
- **Memory the CPU sees is read as bytes.** `Buffer::read(offset, size)` gives a range of that memory as bytes, by reference and without a copy; the caller turns them into its type, and a caller that needs them for longer copies them itself, since the GPU may write there again. `GpuOnly` memory panics. What the GPU wrote is in the bytes only when the frame that wrote them is done and its commands stated `BufferAccess::HostRead` over the range after the last write: by the Vulkan specification waiting for the frame alone does not make the GPU's writes visible to the CPU.
- **Time on the GPU is marked in one timeline scope, and every mark says where its result goes.** `TimelineScope::create(&device, capacity, label)` makes a scope of `capacity` marks; the label names it for debugging, as a buffer's does. The marks of one writer lie together in a record: a `Pod` struct whose fields are `TimestampField`s, one per mark, each the 8 bytes of a result. `write::<T>(command_buffer, stage, destination, destination_offset, field)` takes the next mark itself, the scope keeps the index, records it into the command buffer and remembers where the result is to land: `destination` and `destination_offset` say where the record `T` lies in a buffer, and `field` is a closure that picks the mark's field in it, `|timestamps| &timestamps.start`. The closure can return only a `TimestampField`, so no other field of a record can be named, and no offset is counted by hand: `TimestampField::offset` hands the closure an empty record and takes the distance from the record to the field it gets back. `TimestampStage::Top` marks without waiting for the commands before it, `Bottom` when they are done; an API with no such stages ignores it. `copy(command_buffer)` writes every mark taken since `reset` into its place; it comes once, after the last `write` and outside passes. `reset(command_buffer)` comes first in a frame's commands, outside passes: the marks can be written again and the places are forgotten. Writing more marks than the scope holds panics; `free()` tells how many can still be written before the next `reset`. A result is a count of ticks of the device's clock in the field's `value`, and it is read as any memory the GPU wrote: the destination states `BufferAccess::HostRead` after `copy`, and when the frame is done the record is read whole with `Buffer::read`, by the type that said where its marks go. `Pod` comes from `bytemuck`: a record is plain bytes the GPU writes. `milliseconds(timestamp)` turns such a result into milliseconds: how long a tick lasts is a fact of the device the scope was made on, so the scope does the conversion.
- **A pipeline is built before it is drawn with, and `create` blocks.** The caller reads the compiled shader code itself and hands it over in `PipelineStage`; there is no pipeline cache yet.
- **An image is a container of layers, and a pass draws into layers.** An image is created with a number of layers and makes them itself; `layers()` gives the list, and its length is that number. A layer is one picture of the image with its own chain of mips, and holds them: `ImageLayer::mips()` gives the list, the mip 0 first. There are no mips apart from the layers'. `R::ImageLayer` and `R::ImageMip` are the backend's types: the contract asks of a layer only its mips and of a mip nothing but to be handed on. Whoever needs one picture passes the layer, whoever needs the whole image passes the image: an attachment holds the layer itself, the layer 0 of an image with one, while a shader reads the whole image through its one place in the bindless set and picks a layer by its number. A pass draws into the first mip of a layer. The render area is the size of the first color layer, or of the depth layer when there are no colors; a pass with no attachments panics. `begin` sets no viewport and no scissor: `set_viewport` (an area and a depth range) and `set_scissor` (an area) are called before drawing, and each draw can have its own, as the interface needs.
- **Draw commands are methods of the pass,** recorded between `begin` and `end`. `bind_index_buffer` takes 32-bit indices from an offset in the buffer, as legacy does.
- **Push constants state their own buffers.** A shader declares its push constants in Slang, every buffer as `ReadBuffer` or `ReadWriteBuffer` and every plain value as a `uint` or a `float`, and the builder generates a type of the same name that implements `PushConstants`: `access` states every buffer as read or written by graphics or by compute, after the shader's stages, and `data` lays the addresses and the values out at the offsets of the shader's reflection. `push_constants` calls both, so the caller states nothing for these buffers. A pass is made with `create` before it begins, and its `push_constants` is called before `begin`, since nothing can wait inside a pass; the push constants stay in force across `begin` and pipeline binds, since every pipeline has the same layout. `ComputePass::push_constants` is called before every `dispatch`.
- **Compute is its own pass.** `ComputePass::create` makes it, and `begin` and `end` wrap `bind_pipeline`, `push_constants` and `dispatch`, as Metal's compute encoder and WebGPU's compute pass do; where the API has no compute scope, as Vulkan, they record nothing. A compute pipeline is its own type, built from its own description.
- **A value known when the pipeline is made reaches the shader as a specialization constant.** `SpecializationConstant { id, value }` sets the shader's `[vk::constant_id(id)]`, as legacy `specialization_entries` did. The group size of a compute shader comes from the limits this way, so it changes without rebuilding the shader. Metal has function constants for it and WebGPU pipeline-overridable constants (`override`); DirectX 12 has none and compiles a variant.
- **Buffers state how commands use them.** `access(command_buffer, offset, size, BufferAccess)` says how the next commands use a range of the buffer: read or written by compute, read by graphics shaders, read as indirect commands or as indices, or read by the CPU once the commands are done. It is a command of its own, called before the command that uses the range: before `dispatch`, and before `Pass::begin` for what the pass's draws read, since nothing can wait inside a pass. The buffers in push constants are stated by `push_constants` itself. The backend keeps the state of every range it was told about, as legacy does, and writes the barriers before the next command, only over the parts of the range that have to wait. `fill` states its own write over its range.
- **Every pipeline has the same layout.** Push constants are 128 bytes, the minimum every Vulkan device has, and legacy lived with it. With one size every pipeline layout is the same, so the bindless set is bound once per command buffer and stays bound across pipelines. `push_constants` writes as many bytes as the block takes, from offset 0.
- **The bindless set only writes.** It hands out no indices and keeps none: each `bind_*` writes a descriptor at the index the caller gives, and whoever owns the images owns their indices and when they are used again. The texture store's ids are the places of textures; the images of the renderer get places from their own numbering, after the store's. A place written again replaces the descriptor; a place nobody reads may point at a destroyed image.
- **Images state how commands use them.** `access(command_buffer, ImageAccess)` covers all mips, `access_mip(command_buffer, mip, access)` one: read by graphics shaders or by compute (`GraphicsRead`, `ComputeRead`, the image sampled), or written by compute (`ComputeWrite`, a storage image, read and written). It is called before the command, as `Buffer::access` is. The backend keeps a state per mip and writes barriers only for the mips whose state changes.
- **Shaders reach images and samplers through the bindless set.** It has three arrays: samplers, sampled images and storage images, with sizes from `RhiSettings::bindless`. `bind_sampled` puts the whole image into the sampled array, with all its layers and mips, `bind_sampled_mip` one mip of one layer, `bind_storage` one mip of one layer into the storage array (a storage access has no choice of mip); both take the mip itself, `&R::ImageMip`, taken from its layer; `bind_sampler` a sampler; each writes at the index the caller gives, a `SampledImageIndex`, `StorageImageIndex` or `SamplerIndex`, so an index of one array cannot be given to another. Writing never waits for frames in flight. `bind` binds the set to a command buffer; the renderer calls it once, right after `begin`.
- **`fill` writes a 32-bit value into a range of a buffer** outside passes; the range is a multiple of 4 bytes and the buffer needs `copy_destination`.
- **`draw_indexed_indirect_count` draws up to `max_draw_count` commands.** The commands are tightly packed `{ index_count, instance_count, first_index, vertex_offset, first_instance }` from an offset in `commands`; the count is a `u32` at an offset in `count`. Commands from the count up to `max_draw_count` must be empty (zero indices or instances): whoever writes them clears the range with `fill` first. An API with an indirect count stops at the count; one without it, such as MoltenVK on Metal, draws all `max_draw_count` commands and the empty ones draw nothing, one call each, so `max_draw_count` should be a tight bound. `PhysicalDevice::supports_draw_indirect_count` tells which: the renderer picks its features by it, as it would by support for ray tracing. The buffers need `indirect` in their usage and are stated with `IndirectRead` before the pass.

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
| `PipelineError` | `OutOfMemory`, `Unexpected`; the graphics and the compute pipeline share it |
| `DirectStorageError` | `DeviceLost`, `OutOfMemory`, `Unexpected`; atomic writes share it and never return `DeviceLost` |
| `SamplerError` | `OutOfMemory`, `Unexpected` |
| `BindlessError` | `OutOfMemory`, `Unexpected` |
| `TimelineScopeError` | `OutOfMemory`, `Unexpected` |

`Unexpected` carries what the API returned when it fits no other case.

### Types

```rust
RhiSettings { validation: Validation, frames_in_flight, staging_size, bindless: BindlessLimits }
BindlessLimits { samplers, sampled_images, storage_images }
Validation { api, synchronization, best_practices, gpu_assisted }
PhysicalDeviceKind { Discrete, Integrated, Virtual, Software, Other }
PresentSettings { formats: Vec<PresentFormat>, present_modes: Vec<PresentMode>, composite_alphas: Vec<CompositeAlpha>, image_count, usage: ImageUsage }
PresentFormat { format: Format, color_space: ColorSpace }
PresentMode { Fifo, Mailbox, Immediate }
CompositeAlpha { Opaque, PreMultiplied, PostMultiplied, Inherit }
Format { Bgra8UnormSrgb, Rgba8UnormSrgb, R8Unorm, R16Float, Rgba16Float, D16Unorm, D32Float, Bc7Unorm, Bc7Srgb, Astc4x4Unorm, Astc4x4Srgb }
ColorSpace { SrgbNonlinear }
ImageUsage { color_attachment, depth_attachment, copy_destination, upload, sampled, storage }
ImageAccess { GraphicsRead, ComputeRead, ComputeWrite }
ImageDescription { format: Format, extent, usage: ImageUsage, mip_levels, array_layers }
BufferUsage { storage, index, indirect, copy_source, copy_destination }
BufferAccess { ComputeRead, ComputeWrite, GraphicsRead, IndirectRead, IndexRead, HostRead }
MemoryLocation { CpuToGpu, GpuOnly, GpuToCpu }
BufferDescription { size, usage: BufferUsage, location: MemoryLocation }
WriteToken { sequence }
LoadOp<T> { Clear(T), Load, DontCare }
ColorAttachment { layer: &ImageLayer, load: LoadOp<ClearColor>, store: StoreOp }
DepthAttachment { layer: &ImageLayer, load: LoadOp<f32>, store: StoreOp }
StoreOp { Store, DontCare }
ClearColor { red, green, blue, alpha }
PipelineDescription { label, stages: Vec<PipelineStage>, color_formats: Vec<Format>, depth_format: Option<Format>, view_mask, cull_mode: CullMode, polygon_mode: PolygonMode, front_face: FrontFace, primitive_topology: PrimitiveTopology, depth_bias_enable, depth_bias_constant_factor, depth_bias_slope_factor, depth_test, depth_write, depth_compare_op: CompareOp, msaa_samples: SampleCount, blend_enabled, color_blend: Option<BlendConfig>, alpha_blend: Option<BlendConfig>, color_write_mask: ColorWriteMask }
PipelineStage { code: &'static [u8], fn_name, stage: ShaderStage }
ComputePipelineDescription { label, code: &'static [u8], fn_name, specialization_constants: Vec<SpecializationConstant> }
SpecializationConstant { id, value: u32 }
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
SamplerDescription { mag_filter: Filter, min_filter: Filter, mipmap_mode: MipmapMode, address_mode_u: AddressMode, address_mode_v: AddressMode, address_mode_w: AddressMode, mip_lod_bias, min_lod, max_lod, max_anisotropy: Option<f32>, compare_op: Option<CompareOp>, border_color: BorderColor }
Filter { Nearest, Linear }
MipmapMode { Nearest, Linear }
AddressMode { Repeat, MirroredRepeat, ClampToEdge, ClampToBorder }
BorderColor { TransparentBlack, OpaqueBlack, OpaqueWhite }
SampledImageIndex { index }
StorageImageIndex { index }
SamplerIndex { index }
TimestampField { value }
TimestampStage { Top, Bottom }
```

- `Validation::OFF` turns everything off. Any flag turns API validation on. Each backend maps the flags to its own tools and ignores a flag its API has no tool for.
- `frames_in_flight` is how many frames are prepared ahead; the target's image count is how many drawn images can wait to be shown. More frames than free images do not go further: a frame waits on acquire.
- `staging_size` is the size in bytes of the buffer `DirectStorage` copies through, a batch at a time; a larger write goes through it in pieces. A backend that writes without a staging buffer ignores it.
- `Format` names formats the way DXGI, Metal and WebGPU do. `Format`, `ColorSpace`, `ImageUsage` and `BufferUsage` hold only what is in use; `MemoryLocation` has all three places, two of them not used yet.
- `upload` marks an image `DirectStorage` writes, such as a texture of a material: it is written on the queue of direct storage and read by frames, so the backend shares it between the two queues from its creation, and no ownership moves between them. `copy_destination` is a copy inside a frame. What a frame makes and writes, such as the images of the graph, leaves `upload` off and stays the frame's queue's alone. Sharing does not slow sampling; it can cost an image the lossless compression a driver keeps for itself (DCC on AMD), which block-compressed formats never have. Readers do not know which kind an image is: descriptors, samplers and shaders are the same for both.
- `D32Float` is the depth format, for reverse-z as in legacy. `D16Unorm` is the cheaper depth of shadow maps, which legacy takes on Android.
- `Rgba16Float` is the format of the scene's normals, legacy's `R16G16B16A16_SFLOAT`. `R16Float` is the format of the sun's shadow on the screen, one number per pixel that a compute shader writes, legacy's `R16_SFLOAT`.
- `PipelineDescription` is legacy `PipelineConfig` field for field on the contract's types, with shader code in place of shader keys. It names no layout: every pipeline uses the device's one.
- `SamplerDescription` is legacy's, with `max_anisotropy` and `compare_op` as `Option`s in place of a flag and a value: `None` turns them off.
- `bindless` sizes the three arrays. The Vulkan spec asks for at least 500 000 of each where the update-after-bind features are, and nearly every desktop and Android device gives that or more; M1 through MoltenVK gives a million images but 1024 samplers. The engine asks for 64 samplers and for as many images as it counts: 1280 sampled, the textures of the store and the sampled images of the graph, and 128 storage ones, far below any of them.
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
| `Image` | `VkImage`, a `VkImageView` over the whole image and one per mip of every layer, memory from the allocator | `ID3D12Resource` and its render target view, a committed or placed resource | `MTLTexture` from the device or a heap | `GPUTexture` and its `GPUTextureView` |
| `Buffer` | `VkBuffer` with memory from the allocator, mapped when the CPU sees it; shaders reach it by its device address | `ID3D12Resource` in an upload, default or readback heap | `MTLBuffer` with a shared or private storage mode | `GPUBuffer` with its usage; mapped by `mapAsync` or written by `writeBuffer` |
| `Sampler` | `VkSampler` | a sampler in a shader-visible sampler heap | `MTLSamplerState` | `GPUSampler` |
| `Bindless` | one descriptor set of update-after-bind, partially bound arrays, bound once per command buffer | shader-visible descriptor heaps indexed from the shader | argument buffers | none in core WebGPU: bind groups |
| `Image::access` | an image barrier per run of mips with one state | a resource barrier per subresource | nothing for tracked resources | nothing |
| `Buffer::copy` | `vkCmdCopyBuffer` | `CopyBufferRegion` | `copyFromBuffer` of a blit encoder | `copyBufferToBuffer` of the command encoder |
| `Buffer::copy_to_image` | `vkCmdCopyBufferToImage` | `CopyTextureRegion` from a placed footprint | `copyFromBuffer` to a texture, of a blit encoder | `copyBufferToTexture` of the command encoder |
| `Buffer::address` | `vkGetBufferDeviceAddress`, read once at creation | `GetGPUVirtualAddress` | `gpuAddress` (Metal 3) | none: WebGPU has no buffer addresses |
| `DirectStorage` | a staging buffer, `vkCmdCopyBuffer` and `vkCmdCopyBufferToImage` on the transfer queue from its own thread; the queue's timeline for the GPU, a second timeline for finished writes | DirectStorage's `IDStorageQueue` with `EnqueueSignal` on a fence, or a copy queue with an upload heap | a shared buffer and a blit encoder | `GPUQueue.writeBuffer` and `writeTexture`, `onSubmittedWorkDone` |
| `AtomicWrites` | `vkCmdUpdateBuffer` straight from the written bytes into the frame's command buffer, at most 64 KB a command | `WriteBufferImmediate`, or an upload buffer and `CopyBufferRegion` in the frame's command list | a shared buffer and a blit copy at the start of the frame's command buffer | `GPUQueue.writeBuffer` before the frame's submit |
| `FrameRing` | a command pool per slot, a wait on the timeline | a command allocator per slot, a wait on the fence | a command buffer per frame from the queue, a wait on the shared event | a command encoder per frame; nothing to wait on: the browser paces frames, `onSubmittedWorkDone` reports finished work |
| `Frame::submit` | `vkQueueSubmit2`: waits on the image, signals it drawn and the timeline | `ExecuteCommandLists`, `Signal` | `commit`, `encodeSignalEvent` | `GPUQueue.submit` |
| `Pass` | `vkCmdBeginRendering` with load and store ops | `BeginRenderPass` with beginning and ending access | a render command encoder from a render pass descriptor | `beginRenderPass` with `loadOp` and `storeOp` |
| Pass commands | `vkCmdSetViewport`, `vkCmdSetScissor`, `vkCmdBindPipeline`, `vkCmdPushConstants`, `vkCmdBindIndexBuffer`, `vkCmdDrawIndexed` | `RSSetViewports`, `RSSetScissorRects`, `SetPipelineState`, `SetGraphicsRoot32BitConstants`, `IASetIndexBuffer`, `DrawIndexedInstanced` | `setViewport`, `setScissorRect`, `setRenderPipelineState`, `setVertexBytes` and `setFragmentBytes`, `drawIndexedPrimitives` with the index buffer | `setViewport`, `setScissorRect`, `setPipeline`, push constants only natively in wgpu, `setIndexBuffer`, `drawIndexed` |
| `Pipeline` | `vkCreateGraphicsPipelines` with dynamic rendering formats and the device's layout: the bindless set and the push constants of the settings | `CreateGraphicsPipelineState` with a root signature of root constants | `MTLRenderPipelineState` and `MTLDepthStencilState` | `createRenderPipeline` |
| `draw_indexed_indirect_count` | `vkCmdDrawIndexedIndirectCount` when the device has `drawIndirectCount`, otherwise `vkCmdDrawIndexedIndirect` on `max_draw_count` | `ExecuteIndirect` with a count buffer | no count: an indexed indirect draw per command, or an indirect command buffer with a range the GPU writes | no count and, in the browser, no multi-draw: a `drawIndexedIndirect` per command; natively wgpu has `multi_draw_indexed_indirect_count` with `MULTI_DRAW_INDIRECT_COUNT` (Vulkan, DX12) |
| `ComputePipeline` | `vkCreateComputePipelines` with the device's layout and `VkSpecializationInfo` | `CreateComputePipelineState`, a compiled variant per constant value | `MTLComputePipelineState` from a function made with `MTLFunctionConstantValues` | `createComputePipeline` with `constants` for the `override` values |
| `ComputePass` | nothing to begin or end; `vkCmdBindPipeline`, `vkCmdPushConstants`, `vkCmdDispatch` | `SetPipelineState`, `SetComputeRoot32BitConstants`, `Dispatch` | a compute command encoder: `setComputePipelineState`, `setBytes`, `dispatchThreadgroups` | `beginComputePass`, `setPipeline`, `dispatchWorkgroups` |
| `Buffer::fill` | `vkCmdFillBuffer` | no fill: `ClearUnorderedAccessViewUint` or a copy | `fillBuffer` of a blit encoder | `clearBuffer`, zeroes only |
| `TimelineScope` | a `VkQueryPool` of `VK_QUERY_TYPE_TIMESTAMP`: `vkCmdResetQueryPool`, `vkCmdWriteTimestamp2` at a stage, `vkCmdCopyQueryPoolResults` | a query heap of `D3D12_QUERY_HEAP_TYPE_TIMESTAMP`: `EndQuery`, `ResolveQueryData`; no stage | an `MTLCounterSampleBuffer` of the timestamp counter set: `sampleCountersInBuffer`, `resolveCounters` of a blit encoder; no stage | a `GPUQuerySet` of timestamps: `timestampWrites` at the beginning and the end of a pass, `resolveQuerySet`; no stage |
| Barriers | `vkCmdPipelineBarrier2` with layouts, access and stages, written by the backend before the command that needs them; for buffers over the ranges `access` stated and `fill` and atomic writes wrote | `ResourceBarrier` with resource states, or enhanced barriers with layout, access and sync | nothing for tracked resources: Metal tracks hazards itself; stage barriers on the encoder for untracked resources and in Metal 4 | nothing: WebGPU tracks resource usage itself |

MoltenVK runs the Vulkan backend on Metal through the portability extensions, which the backend enables when they are offered; a native Metal backend would be its own crate.
