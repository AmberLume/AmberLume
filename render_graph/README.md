[← AmberLume](../README.md)

# render_graph

The frame as a sequence of features. The graph keeps the features in the order they were added and runs them one after another every frame. It is a wrapper: features are written in their own crates and added from outside.

---

## Why

- **A feature is a block of work, not a pass.** Environment, shadows, culling: each holds its own state and logic and decides every frame what to run. Some never draw.
- **No nodes and no list of them.** A step of a feature is its private method; `execute` calls the steps needed this frame. Nothing is sorted, so nothing is collected: the order of the frame is the order of the calls.
- **A feature is on when it is added.** The renderer builds the graph once with the features it needs; there is no `is_enabled`. A feature with nothing to do this frame (bloom at zero) calls nothing, and the graph is not rebuilt.
- **Images come by handle, as in the legacy graph.** The graph's image scope, reached with `image_scope()`, gives a `VirtualImage` for a placeholder or for an image it creates from a description, and keeps the physical image under it. Whoever got the handle passes it to the features that use it; an imported image is bound every frame. A feature gets the image's record with `get_physical`, an `ImageResource`, and everything about the image comes from it, as a slice's buffer and place come from its `BufferSlice`. An image a shader reads or writes is found there by its place in the bindless set, and those places are the ways the image is seen, so they lie with the image: a blueprint whose usage says `sampled` takes one place among the sampled images, for the whole image, and one that says `storage` takes a place among the storage images for every mip of every layer. Places are taken only for what the usage asks. A feature asks the record for the layers a pass draws into with `layers()` and for its places with `sampled()` and `storage(layer, mip)`, and sends the places to its shader in the push constants.
- **Data comes by slice.** A buffer of the RHI is one buffer with no offset; the graph hands out slices of buffers: the whole of an imported buffer, a piece of the CPU-to-GPU heap the CPU writes, or a piece of the GPU-only heap the GPU writes, the same `BufferSlice` for all. The buffer slice scope, reached with `buffer_slice_scope()`, gives a `VirtualSlice` for each; a feature gets the slice with `get_physical` and writes its data into it, or reserves it for the GPU. The graph keeps the memory and the handles; the copy is the slice's and the RHI's.
- **The graph does not know Vulkan.** It is generic over `R: Rhi` to hand the RHI's parts to the features; the backend is picked once, by the renderer, and every call is static.
- **The graph measures every feature.** `execute` gets a scope of [`metric_store`](../metric_store/README.md) and, for each feature, opens a scope in it named by the feature's `name()`, starts a `Stopwatch`, runs the feature, stops the stopwatch and pushes the time into that scope as `execute`. The feature's scope goes to it in the context as `metric_scope`.
- **A feature measures its passes the same way, with the same calls.** Before a pass it opens a scope in `context.metric_scope` and starts a `Stopwatch`; after the pass it stops the stopwatch and pushes the time into the pass's scope as `execute`. There is nothing between the feature and these calls: no wrapper runs a pass. So the pass lies inside its feature in the tree.
- **The GPU-to-CPU heap starts a frame zeroed.** `execute` fills the heap's buffer of the frame with zeros with one command before the features, so a shader adds to its counters from zero and no feature zeroes its own slice there. The command runs on the GPU with the frame, so the CPU still sees what the buffer held.
- **Where a slice of the GPU-to-CPU heap lay is remembered apart from the graph.** Such a slice is taken anew every frame, so its place changes, and what the GPU wrote there is ready only when the frame slot comes around. `ReadbackScope` keeps the places by handle, each the slice's allocation, its offset and size: `bind(handle, slice)` remembers where the slice lies in the frame being recorded, `get::<T>(handle)` gives the record `T` that lay at the handle's place when this frame slot was used last, or none: it reads that range of the heap's buffer with the RHI's `Buffer::read` and turns the bytes into `T`. A slice that holds several records of one type, as one per cascade of the shadows, is read whole with `get_array::<T>(handle)`: as many `T` as the slice's size holds. `begin_frame(frame_number)` takes the frame's slot. There is one map of places per slot: `get` reads the slot's map and `bind` writes over it, so in a frame a feature reads first and binds after; a `get` after the `bind` would give the place of the frame being recorded. A handle that was never bound gives none, and one that is bound no more keeps its last place. The scope keeps places and reads by them; it reserves nothing. It holds a duplicate of the GPU-to-CPU heap, given to `create`: whoever makes the scope takes it from the buffer slice scope's `gpu_to_cpu_heap` field with its own label, as every duplicate is taken by the one who holds it. So a reader passes only the handle and cannot read another buffer, and the heap gives the buffer of the frame's slot: the heap has a buffer per frame in flight, which is why the scope holds the heap and not one buffer. `destroy` lets the duplicate go, and has to come before the graph is destroyed, since the buffer slice scope unwraps the heap. After the features `execute` states `BufferAccess::HostRead` over the buffer of the GPU-to-CPU heap, so what the GPU wrote this frame is visible to the CPU when the slot comes around. The graph does not own it: whoever runs the graph keeps the scope, begins its frames and hands it to `execute`, which puts it into each feature's context.
- **Time on the GPU is marked in a timeline scope the graph is handed.** `execute` gets the RHI's `TimelineScope` beside the readback scope: it resets the scope before anything else, puts it into each feature's context, and after the features copies every mark to its place, before the `HostRead` over the GPU-to-CPU heap. Last it tells how many marks the frame left unwritten: the scope's `free()`, as the count `free` in the metric scope `timeline scope`. A feature keeps its marks in one record, a `Pod` struct of the RHI's `TimestampField`s with a field per mark, lying in a slice of the GPU-to-CPU heap it reserves for the whole record every frame and binds in the readback scope. It marks a moment with `context.timeline_scope.write`, naming the record's type, the slice's buffer and offset, and the field the moment goes to with a closure, `|timestamps| &timestamps.start`. So the record is read as any other record the GPU wrote, whole and by the same type, with `context.readback_scope.get`; a field's `value` is the device's ticks, turned into milliseconds with `context.timeline_scope.milliseconds`. What a feature tells is the time between two of its marks: it subtracts them itself and pushes the difference as a `Timestamp` node into the metric scope of the pass the marks bound, next to the time the CPU took to record that pass. A mark that was not written in a frame reads as zero, since the graph zeroes the heap. A mark is one moment with a field of its own; marks are not paired, and the feature that reads them says which two bound a span. The graph does not own the timeline scope, as it does not own the readback scope.
- **The graph tells how much of its heaps a frame took.** After the features `execute` opens a scope for each heap in the scope it was given, `cpu to gpu heap`, `gpu only heap` and `gpu to cpu heap`, and each heap writes its own numbers there, in bytes: `size` of its buffer and `used`, what was handed out this frame. The heap is one buffer per frame with a top that only grows, so there are no blocks and no peak to tell.
- **The name says what it is.** A feature is named `… feature`, a pass `… pass`: `main feature` holds `main pass`. A reader of the tree tells them apart without knowing the graph.
- **The graph does not know the snapshot.** It is generic over the snapshot type `S` as well: the renderer names it, `FrameSnapshot`, and the context carries it to the features. So the graph does not depend on `render`, and `render` nests `GraphSettings` into its own settings.

---

## How

```rust
let mut graph = Graph::<VulkanRhi, FrameSnapshot>::create(&device, &bindless, frames_in_flight, GraphSettings { initial_cpu_to_gpu_heap_size, initial_gpu_only_heap_size, initial_gpu_to_cpu_heap_size }, ImageCounts { textures, sampled, storage })?;
let target_image = graph.image_scope().get_placeholder("target");
let main_image = graph.image_scope().create_from_description("main", blueprint);
let parameters = graph.buffer_slice_scope().get_cpu_to_gpu_placeholder("parameters");
let commands = graph.buffer_slice_scope().get_gpu_only_placeholder("commands");
let environment = EnvironmentFeature::create(&mut graph, target_image);
graph.add(environment);

graph.buffer_slice_scope().begin_frame(snapshot.frame_number);
graph.image_scope().set_target_size(image.image().size())?;
graph.image_scope().bind(target_image, image.image().duplicate("image scope"));
graph.execute(command_buffer, &snapshot, &mut readback_scope, &mut timeline_scope, &mut metric_scope)?;

graph.destroy();
```

Inside a feature:

```rust
let target = context.image_scope.get_physical(self.target);
let layer = &target.layers()[0];
let parameters = context.buffer_slice_scope.get_physical(self.parameters);
parameters.write(&[values]);

let mut pass_scope = context.metric_scope.open_scope("main pass");
let stopwatch = Stopwatch::start();

let pass = R::Pass::create();

pass.begin(context.command_buffer, &colors, None);
pass.end(context.command_buffer);

let execute = stopwatch.stop();

pass_scope.push(MetricNode::Measurement {
    name: "execute".into(),
    range: execute,
});
```

Time marks. A feature's marks are the fields of its record:

```rust
#[repr(C)]
#[derive(Pod, Zeroable, Copy, Clone)]
pub(crate) struct MainTimestamps {
    pub start: TimestampField,
    pub end: TimestampField,
}
```

The record the frame slot wrote last time is read first; then the slice of the record is reserved and bound, and a mark is written where its moment is to be taken, into the field the closure picks:

```rust
let timestamps = context.buffer_slice_scope.get_physical(self.timestamps);

let written_timestamps = context.readback_scope.get::<MainTimestamps>(self.timestamps);

timestamps.reserve(size_of::<MainTimestamps>() as u64);

context.readback_scope.bind(self.timestamps, timestamps);

context.timeline_scope.write::<MainTimestamps>(
    context.command_buffer,
    TimestampStage::Top,
    timestamps.buffer(),
    timestamps.offset(),
    |timestamps| &timestamps.start,
);
```

After the pass, the time between the two marks of the record that was read goes into the pass's scope, next to `execute`, and the mark of the pass's end is written:

```rust
if let Some(written_timestamps) = written_timestamps {
    let start = context.timeline_scope.milliseconds(written_timestamps.start.value);
    let end = context.timeline_scope.milliseconds(written_timestamps.end.value);

    pass_scope.push(MetricNode::Timestamp {
        name: "gpu execute".into(),
        value: end - start,
    });
}

context.timeline_scope.write::<MainTimestamps>(
    context.command_buffer,
    TimestampStage::Bottom,
    timestamps.buffer(),
    timestamps.offset(),
    |timestamps| &timestamps.end,
);
```

| Type | What it is |
|---|---|
| `Graph<R, S>` | The features in the order they were added, the image scope and the buffer slice scope |
| `GraphSettings` | `initial_cpu_to_gpu_heap_size`: the size of each buffer of the CPU-to-GPU heap; `initial_gpu_only_heap_size`: the size of each buffer of the GPU-only heap; `initial_gpu_to_cpu_heap_size`: the size of each buffer of the GPU-to-CPU heap |
| `ImageCounts` | How many images the engine has, in the order of their places in the bindless set: `textures`, the textures of the store, first among the sampled images; `sampled`, the images of the graph a shader samples, after them; `storage`, the images of the graph a shader writes. The graph is handed the whole object and counts its own places from it |
| `Feature<R, S>` | `name()`: the name of its metric scope, `… feature`; `execute(&mut self, context)` every frame; `destroy(self: Box<Self>)` once |
| `FeatureContext<'frame, R, S>` | One feature's run in one frame, made by `execute` for each feature: the command buffer, both scopes, the readback scope and the timeline scope it was handed, the snapshot of type `S`, the feature's `metric_scope` |
| `ReadbackScope<R>` | The places of slices by handle, a map per frame slot, and a duplicate of the heap they lie in: `create(frames_in_flight, heap)`, `begin_frame`, `get`, which reads the record at the place the slot's map holds, `get_array`, which reads the whole slice at that place as records of one type, one after another, `bind`, which writes the new place over it, `destroy` |
| `ImageScope<R>` | The images by handle, as the legacy scope: `get_placeholder`, `create_from_description`, `bind`, `set_target_size`, `get_physical` |
| `ImageResource<R>` | One image of the scope, what `get_physical` gives: `layers()`, the layers of the image, what a pass draws into; `size()`; `access(command_buffer, access)`, which states how the next commands use the image; `sampled()`, its place among the sampled images of the bindless set; `storage(layer, mip)`, the place of a mip of a layer among the storage images |
| `ImageBlueprint` | An image the scope creates: its size, format, usage, mip levels and layers |
| `ImageSize` | `Target { pow }`: the target's size shifted right by `pow` (half, quarter); `Absolute { extent }`: a fixed size (shadow cascades) |
| `VirtualImage` | The handle of an image |
| `BufferSliceScope<R>` | The slices by handle and the three heaps: `import`, `get_cpu_to_gpu_placeholder`, `get_gpu_only_placeholder`, `get_gpu_to_cpu_placeholder`, `begin_frame`, `get_physical`; the field `gpu_to_cpu_heap`, from which the readback scope's duplicate is taken |
| `FrameHeap<R>` | One heap of the buffer slice scope, a buffer per frame in flight. Outside the crate it is only passed on, as the duplicate `ReadbackScope::create` takes |
| `BufferSlice<R>` | A slice of a buffer: `buffer`, `write`, `offset`, `size` |
| `VirtualSlice` | The handle of a slice |
| `DrawList` | The handles of one indirect draw: `commands`, `draw_count`, `draw_submeshes` |

### Images

- The images live in one map by handle. An `ImageResource` keeps its label and its source; the source keeps the physical image as an `Option`: `Some` when it is there, `None` when it is not.
- The source is where the image comes from: `Imported` holds a duplicate of an image whose `Original` stays with its owner (the legacy scope kept raw Vulkan handles), `Transient` the blueprint and the image the scope creates itself.
- `get_placeholder(label)` gives a handle for an image whose physical image comes every frame, as the legacy graph does for the target: an `Imported` one with no image. The renderer imports one now: its target.
- `create_from_description(label, blueprint)` gives a handle for an image the scope creates itself, as legacy `create_image`: a `Transient` one with no image.
- `bind(handle, duplicate)` puts the duplicate into an imported image. Binding a transient image panics: its image is the scope's.
- The scope creates its images in `set_target_size`, which the renderer calls every frame with the target's size. It goes over the transient images: one with no image, or whose size is not its blueprint's size for this target, is made again. No last size is kept: the image's own size is compared, so an absolute image is made once and a failed one is tried again the next frame. The old image is destroyed at once: the size changes only after a swapchain rebuild, which has waited for the queue to be idle.
- Creating an image takes a duplicate of the device, so the scope keeps one, taken in `Graph::create`.
- The scope hands out the places of its images in the bindless set. It is handed the `ImageCounts` of the engine whole, through `Graph::create`, and counts its two runs from them in order: the sampled ones begin at the offset `textures`, the count of the places before them, and count `sampled`; the storage ones begin at zero and count `storage`. A counter goes over each run. Nothing is given back: an image of the graph lives as long as the graph.
- `create_from_description` takes the places the blueprint's usage asks for: one sampled place for the whole image when it says `sampled`, a storage place for every mip of every layer when it says `storage`, kept by layer and mip. The `ImageResource` keeps them: `sampled`, an `Option`, and `storage`, a list by mip. Running out of places panics with the image's label. An imported image takes none: no shader reads one yet.
- The descriptors are written where a physical image appears: right after `set_target_size` creates one, with `bind_sampled` and `bind_storage` of the bindless set, so an image made again lands in the same places. `bind_storage` gets the mip itself: the scope walks the image's `layers()` and each layer's `mips()` beside the places. The scope keeps a duplicate of the bindless set for that, taken in `Graph::create`.
- `get_physical` gives a reference to the image's record itself, as the buffer slice scope gives the slice. The record answers for the image, and a feature works with the record alone: the image of the RHI under it is not given out. `layers()` gives the layers of the image, which an attachment of a pass takes (layer 0 of an image with one), `size()` its size, and `access` states a use of the whole image before a shader reads or writes it; a record with no physical image in this frame panics with its label. `sampled()` gives the sampled place, one for the whole image with all its layers, and `storage(layer, mip)` the storage place of a mip of a layer, and an image without one panics with its label. The places are not asked from the scope apart from the image.
- An imported image is bound for one `execute`: at its end `release` clears the image of every `Imported` one, dropping the duplicates, so the owner can destroy or rebuild the image between frames (the swapchain does on resize). Transient images keep theirs.
- A pool by label, to keep the images across a rebuild of the graph, comes with the rebuild.

### Slices

- The slices live in one map by handle, and `get_physical` gives a reference to the slice itself. A `BufferSlice` keeps its label, its source and its allocation: the offset and the size of the data in its buffer. The allocation says the data is there.
- The source is where the memory comes from: `Imported` holds a duplicate of the imported buffer, `Transient` a duplicate of one of the three heaps. A heap's methods are the crate's own: a feature gets the memory with `buffer()`, the imported buffer or the heap's current one.
- `import(label, duplicate)` gives a handle for a whole buffer whose data is known before the frames: static data, such as terrain or entities. Its slice has the allocation from the start, offset 0 and the buffer's size, and keeps the duplicate until `destroy`, across frames; rebinding an import comes when it is needed.
- `get_cpu_to_gpu_placeholder(label)` gives a handle for data of one frame the CPU writes: a `Transient` slice of the CPU-to-GPU heap with no allocation.
- `get_gpu_only_placeholder(label)` gives a handle for data of one frame the GPU writes, such as indirect commands: a `Transient` slice of the GPU-only heap with no allocation. The two methods are legacy `create_upload_buffer` and `create_device_buffer`.
- `get_gpu_to_cpu_placeholder(label)` gives a handle for data of one frame the GPU writes and the CPU is to read: a `Transient` slice of the GPU-to-CPU heap with no allocation, taken with `reserve` as a slice of the GPU-only heap.
- `gpu_to_cpu_heap` is a public field of the scope: whoever makes a `ReadbackScope` takes a duplicate of the heap from it, `gpu_to_cpu_heap.duplicate(label)`. `FrameHeap` is exported so that the duplicate has a type to be named by; its methods stay inside the crate, so outside it the heap is only passed on.
- `BufferSlice::write(data)` takes bytes, as the RHI's `Buffer::write` does: a feature turns its records into them with `bytemuck::cast_slice`. It panics on an imported slice: where its memory lives is not the graph's to know, and the write would spoil data within the frame. On a slice of the GPU-only heap the RHI's `Buffer::write` panics: the CPU cannot reach that memory. A transient slice takes a piece of exactly the data's size from its heap, sets its allocation and copies the data into the heap's current buffer. A second write in a frame panics: the first piece would be lost.
- `offset` and `size` read the allocation; a slice with none panics with its label: there is nothing to read.
- Several slices are held and written at once by `&`: the allocation is a `OnceLock`, set once in a frame; the heap's frame and top are atomics; the RHI's `Buffer::write` takes the buffer by `&`. Nothing is added to the map during a frame, so it is a plain `HashMap`. The context holds both scopes by `&`.
- The CPU-to-GPU heap is one `CpuToGpu` storage buffer per frame in flight, `initial_cpu_to_gpu_heap_size` each, made with the graph. The scope keeps the heaps' `Original`s, the transient slices their duplicates. `begin_frame(frame_number)` resets each heap's top to zero, takes the buffer `frame_number % frames_in_flight` and filters the slices by source: a `Transient` one loses its allocation, an `Imported` one keeps it. The frame ring hands out a slot only when the GPU is done with it.
- Pieces are aligned to 16 bytes: a shader reads a slice by its address, which must be aligned for the largest type in it, a `float4` (a `float4x4` is four of them); the legacy heap took the same. Where buffers are bound with offsets, as in WebGPU, the alignment will come from the device.
- Slices go by scope. The renderer makes the slices several features share and passes their handles in; a slice only one feature uses, such as scratch data between its passes, the feature makes itself in `create` from the `&mut BufferSliceScope` it gets, and keeps the handle.
- `BufferSlice::reserve(size)` takes a piece of the slice's heap and sets its allocation without copying anything: the GPU writes it within the frame. It panics on an imported slice and on a second reserve in a frame.
- The three heaps are one type, `FrameHeap`, made with three descriptions, as legacy's upload and device heaps are one `DynamicHeap`, and named by their memory: the CPU-to-GPU heap is `CpuToGpu` storage of `initial_cpu_to_gpu_heap_size`, the GPU-only heap `GpuOnly` with `storage`, `indirect` and `copy_destination` of `initial_gpu_only_heap_size`, the GPU-to-CPU heap `GpuToCpu` with `storage` and `copy_destination` of `initial_gpu_to_cpu_heap_size`. Each has a buffer per frame in flight; `begin_frame` resets all three and takes the frame's buffer in each.
- A full heap panics. Growth comes later.
- `DrawList` keeps the three handles of an indirect draw together: the commands, the draw count and the per-draw records. The features that build commands take it whole and the one that draws takes it whole, so a draw cannot get the commands of one list and the count of another. The graph only carries it, as the legacy graph carried `DrawBucket`.

### Frame

- The context gives the RHI's parts as they are: a feature makes, begins and ends its passes itself (`R::Pass::create`, `pass.begin`, `pass.end`). Wrappers come when something has to happen around every pass.
- The context carries the snapshot itself; a feature implements `Feature<R, S>` for the snapshot it reads, `FrameSnapshot`, and reads the frame's data from it.
- `destroy` destroys the features in order; each feature logs it. A feature with GPU resources releases them there. Then the image scope destroys the images it created. The buffer slice scope drops its slices first, releasing their duplicates of the imported buffers and of the heaps, and then destroys both heaps with their buffers.
