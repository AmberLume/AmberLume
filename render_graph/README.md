[← AmberLume](../README.md)

# render_graph

The frame as a sequence of features. The graph keeps the features in the order they were added and runs them one after another every frame. It is a wrapper: features are written in their own crates and added from outside.

---

## Why

- **A feature is a block of work, not a pass.** Environment, shadows, culling: each holds its own state and logic and decides every frame what to run. Some never draw.
- **No nodes and no list of them.** A step of a feature is its private method; `execute` calls the steps needed this frame. Nothing is sorted, so nothing is collected: the order of the frame is the order of the calls.
- **A feature is on when it is added.** The renderer builds the graph once with the features it needs; there is no `is_enabled`. A feature with nothing to do this frame (bloom at zero) calls nothing, and the graph is not rebuilt.
- **Images come by handle, as in the legacy graph.** The graph's image scope, reached with `image_scope()`, gives a `VirtualImage` for a placeholder or for an image it creates from a description, and keeps the physical image under it. Whoever got the handle passes it to the features that use it; an imported image is bound every frame. A feature gets the physical image with `get_physical`.
- **Data comes by slice.** A buffer of the RHI is one buffer with no offset; the graph hands out slices of buffers: the whole of an imported buffer or a piece of the frame heap, the same `BufferSlice` for both. The buffer slice scope, reached with `buffer_slice_scope()`, gives a `VirtualSlice` for each; a feature gets the slice with `get_physical` and writes its data into it. The graph keeps the memory and the handles; the copy is the slice's and the RHI's.
- **The graph does not know Vulkan.** It is generic over `R: Rhi` to hand the RHI's parts to the features; the backend is picked once, by the renderer, and every call is static.
- **The graph does not know the snapshot.** It is generic over the snapshot type `S` as well: the renderer names it, `FrameSnapshot`, and the context carries it to the features. So the graph does not depend on `render`, and `render` nests `GraphSettings` into its own settings.

---

## How

```rust
let mut graph = Graph::<VulkanRhi, FrameSnapshot>::create(&device, frames_in_flight, GraphSettings { initial_frame_heap_size })?;
let target_image = graph.image_scope().get_placeholder("target");
let main_image = graph.image_scope().create_from_description("main", blueprint);
let parameters = graph.buffer_slice_scope().get_placeholder("parameters");
graph.add(EnvironmentFeature::create(target_image));

graph.buffer_slice_scope().begin_frame(snapshot.frame_number);
graph.image_scope().set_target_size(&device, image.image().size())?;
graph.image_scope().bind(target_image, image.image().duplicate("image scope"));
graph.execute(command_buffer, &snapshot)?;

graph.destroy();
```

Inside a feature:

```rust
let image = context.image_scope.get_physical(self.target);
let parameters = context.buffer_slice_scope.get_physical(self.parameters);
parameters.write(&[values]);
```

| Type | What it is |
|---|---|
| `Graph<R, S>` | The features in the order they were added, the image scope and the buffer slice scope |
| `GraphSettings` | `initial_frame_heap_size`: the size of each buffer of the frame heap |
| `Feature<R, S>` | `execute(&mut self, context)` every frame, `destroy(self: Box<Self>)` once |
| `Context<'frame, R, S>` | One frame, made by `execute`: the command buffer, both scopes, the snapshot of type `S` |
| `ImageScope<R>` | The images by handle, as the legacy scope: `get_placeholder`, `create_from_description`, `bind`, `set_target_size`, `get_physical` |
| `ImageBlueprint` | An image the scope creates: its size, format, usage, mip levels and layers |
| `ImageSize` | `Target { pow }`: the target's size shifted right by `pow` (half, quarter); `Absolute { extent }`: a fixed size (shadow cascades) |
| `VirtualImage` | The handle of an image |
| `BufferSliceScope<R>` | The slices by handle and the frame heap: `import`, `get_placeholder`, `begin_frame`, `get_physical` |
| `BufferSlice<R>` | A slice of a buffer: `buffer`, `write`, `offset`, `size` |
| `VirtualSlice` | The handle of a slice |

### Images

- The images live in one map by handle. An `ImageResource` keeps its label and its source; the source keeps the physical image as an `Option`: `Some` when it is there, `None` when it is not.
- The source is where the image comes from: `Imported` holds a duplicate of an image whose `Original` stays with its owner (the legacy scope kept raw Vulkan handles), `Transient` the blueprint and the image the scope creates itself.
- `get_placeholder(label)` gives a handle for an image whose physical image comes every frame, as the legacy graph does for the target: an `Imported` one with no image. The renderer imports one now: its target.
- `create_from_description(label, blueprint)` gives a handle for an image the scope creates itself, as legacy `create_image`: a `Transient` one with no image.
- `bind(handle, duplicate)` puts the duplicate into an imported image. Binding a transient image panics: its image is the scope's.
- The scope creates its images in `set_target_size`, which the renderer calls every frame with the device and the target's size. It goes over the transient images: one with no image, or whose size is not its blueprint's size for this target, is made again. No last size is kept: the image's own size is compared, so an absolute image is made once and a failed one is tried again the next frame. The old image is destroyed at once: the size changes only after a swapchain rebuild, which has waited for the queue to be idle.
- Creating an image takes the device's `Original`, as every part's `create` does, so the scope gets it in `set_target_size` and keeps no duplicate of it.
- `get_physical` gives a reference to the physical image; an image with none panics with its label.
- An imported image is bound for one `execute`: at its end `release` clears the image of every `Imported` one, dropping the duplicates, so the owner can destroy or rebuild the image between frames (the swapchain does on resize). Transient images keep theirs.
- A pool by label, to keep the images across a rebuild of the graph, comes with the rebuild.

### Slices

- The slices live in one map by handle, and `get_physical` gives a reference to the slice itself. A `BufferSlice` keeps its label, its source and its allocation: the offset and the size of the data in its buffer. The allocation says the data is there.
- The source is where the memory comes from: `Imported` holds a duplicate of the imported buffer, `Transient` a duplicate of the frame heap. The heap is not seen from outside the graph: a feature gets the memory with `buffer()`, the imported buffer or the heap's current one.
- `import(label, duplicate)` gives a handle for a whole buffer whose data is known before the frames: static data, such as terrain or entities. Its slice has the allocation from the start, offset 0 and the buffer's size, and keeps the duplicate until `destroy`, across frames; rebinding an import comes when it is needed.
- `get_placeholder(label)` gives a handle for data of one frame: a `Transient` slice of the heap with no allocation.
- `BufferSlice::write(data)` panics on an imported slice: where its memory lives is not the graph's to know, and the write would spoil data within the frame. A transient slice takes a piece of exactly the data's size from its heap, sets its allocation and copies the data into the heap's current buffer. A second write in a frame panics: the first piece would be lost.
- `offset` and `size` read the allocation; a slice with none panics with its label: there is nothing to read.
- Several slices are held and written at once by `&`: the allocation is a `OnceLock`, set once in a frame; the heap's frame and top are atomics; the RHI's `Buffer::write` takes the buffer by `&`. Nothing is added to the map during a frame, so it is a plain `HashMap`. The context holds both scopes by `&`.
- The frame heap is one `CpuToGpu` storage buffer per frame in flight, `initial_frame_heap_size` each, made with the graph. The scope keeps the heap's `Original`, the transient slices its duplicates. `begin_frame(frame_number)` resets the heap's top to zero, takes the buffer `frame_number % frames_in_flight` and filters the slices by source: a `Transient` one loses its allocation, an `Imported` one keeps it. The frame ring hands out a slot only when the GPU is done with it.
- Pieces are aligned to 16 bytes: a shader reads a slice by its address, which must be aligned for the largest type in it, a `float4` (a `float4x4` is four of them); the legacy heap took the same. Where buffers are bound with offsets, as in WebGPU, the alignment will come from the device.
- A full heap panics. Growth comes later; a `GpuOnly` heap for slices the GPU writes (culling) comes with `reserve`: a second heap in the scope, picked by the location in a slice's blueprint.

### Frame

- The context gives the RHI's parts as they are: a feature begins and ends its passes itself (`R::Pass::begin`, `pass.end`). Wrappers come when something has to happen around every pass.
- The context carries the snapshot itself; a feature implements `Feature<R, S>` for the snapshot it reads, `FrameSnapshot`, and reads the frame's data from it.
- `destroy` destroys the features in order; each feature logs it. A feature with GPU resources releases them there. Then the image scope destroys the images it created. The buffer slice scope drops its slices first, releasing their duplicates of the imported buffers and of the heap, and then destroys the heap with its buffers.
