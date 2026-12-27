[← AmberLume](../../README.md)

# ui_feature

Draws the UI of a frame into the target, last, over what [`main_feature`](../main/README.md) drew. A feature of [`render_graph`](../../render_graph/README.md); it draws the frame's `UiFrame` from [`render`](../../render/README.md) and knows nothing of the UI library that built it.

---

## Why

- **The UI is laid out outside the renderer.** `ui` lays it out with yakui on the engine's side and hands the renderer, with the frame, a description of what to draw: vertices, indices, draw calls with a clip and what they are painted with. The state of the widgets (drag, scroll) stays with yakui, so nothing comes back from the renderer.
- **The images of the UI are textures.** `ui` puts the pixels of yakui's images into the texture store with `insert`, as bytes already in memory, and they load like any texture: through the GPU store of textures, `TextureBackend` and direct storage, at a place the texture store gave. A draw call carries that place. So the feature keeps no images, copies no pixels and waits out no frames in flight: the texture store does that for every texture.
- **Push constants once per pass.** A graphics pass pushes its push constants before `begin`, since their barriers cannot be written inside rendering. What a draw call has of its own, its image and how it is painted, is a record in the frame's `ui draws` slice: `first_instance` is the number of the draw call, and the shader takes the record by `SV_VulkanInstanceID`, as `main` takes its `DrawSubmesh`.

---

## How

```rust
let ui = UiFeature::<R>::create(&device, &mut graph, &settings.formats, reader, target, samplers.linear_clamp())?;
graph.add(ui);
```

- `create` reads `shaders/ui.shader` and builds the pipeline: vertex and fragment entry points `main`, one color target of `formats.target`, no depth, no culling, blending with premultiplied alpha (one, and one minus the source alpha), as the legacy UI pass did. It makes three slices in the CPU-to-GPU heap, `ui vertices`, `ui indices` and `ui draws`, and the slice of its time marks in the GPU-to-CPU heap, `ui timestamps`.
- `execute` measures how long the pass took on the GPU, as [`main_feature`](../main/README.md) does. Its marks are the fields of `UiTimestamps` (`data/ui_timestamps.rs`), a `Pod` record of the RHI's `TimestampField`s: `start` and `end`. Every frame, before it looks at the draw calls, it reads the record the frame slot wrote last time with `context.readback_scope.get`, then reserves the slice for the record and binds it in the readback scope. So the place the slot remembers is always the one of its last frame: a frame without draw calls writes no marks, and its record reads as zeros, a time of zero. Right before the pass it writes a `Top` mark into `start` with `context.timeline_scope.write`, and after the pass a `Bottom` mark into `end`. The time between the two marks of the record it read, in milliseconds, goes into the pass's metric scope next to `execute`, as the `Timestamp` node `gpu execute`; a frame without draw calls has no pass and tells no time.
- A frame without draw calls draws nothing. Otherwise the feature writes the vertices, the indices and a `UiDraw { image, mode }` per draw call: `Color` for `UiPaint::Color`, `Image` and `Text` with the place of their image. It states the indices as an index buffer and fills `UiPushConstants` with the vertices, the draws and the place of the sampler. It records `create`, `push_constants`, `begin` with the target loaded and stored, the viewport over the target, the pipeline and the index buffer, then per draw call a scissor (its clip, or the whole target) and `draw_indexed` with `first_instance` set to its number.
- The vertex shader turns the position, from 0 to 1 over the target, into clip space (`* 2 - 1`), as the legacy shader did. The fragment shader returns the color for `Color`, the color times the image for `Image`, and the color times the red channel of the image for `Text`: the glyph atlas is `R8Unorm` and holds coverage.
- `destroy` destroys the pipeline.
