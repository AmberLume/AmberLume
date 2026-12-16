[← AmberLume](../../README.md)

# ui_feature

Draws the UI of a frame into the target, last, over what [`main_feature`](../main/README.md) drew. A feature of [`render_graph`](../../render_graph/README.md); it draws the frame's `UiFrame` from [`render`](../../render/README.md) and knows nothing of the UI library that built it.

---

## Why

- **The UI is laid out outside the renderer.** `ui` lays it out with yakui on the engine's side and hands the renderer, with the frame, a description of what to draw: vertices, indices, draw calls with a clip and an image. The state of the widgets (drag, scroll) stays with yakui, so nothing comes back from the renderer.
- **The images of the UI belong to the renderer.** yakui sends an image once when it appears and again when it changes. The feature keeps the image, copies its pixels within the frame and writes it into the bindless set; the engine holds no GPU image.
- **Push constants once per pass.** A graphics pass pushes its push constants before `begin`, since their barriers cannot be written inside rendering. What a draw call has of its own, its image and whether it is textured, is a record in the frame's `ui draws` slice: `first_instance` is the number of the draw call, and the shader takes the record by `SV_VulkanInstanceID`, as `main` takes its `DrawSubmesh`.
- **An image is destroyed only when no frame reads it.** `vulkan_rhi` destroys an image at once, while the frames in flight may still read it. A removed or replaced image waits `frames_in_flight` frames by the frame's number before it is destroyed and its place in the sampled array is given out again.

---

## How

```rust
let ui = UiFeature::<R>::create(&device, &bindless, &mut graph, settings.rhi.frames_in_flight, &settings.formats, reader, target, samplers.linear_clamp(), SampledImageIndex { index: max_textures })?;
graph.add(ui);
```

- `create` reads `shaders/ui.shader` and builds the pipeline: vertex and fragment entry points `main`, one color target of `formats.target`, no depth, no culling, blending with premultiplied alpha (one, and one minus the source alpha), as the legacy UI pass did. It makes four slices in the CPU-to-GPU heap, `ui vertices`, `ui indices`, `ui draws` and `ui pixels`, and keeps duplicates of the device and the bindless set.
- Images:
  - a `UiImageChange::Write` of a new image, or of one with another size or format, creates an image that can be sampled and copied into, gives it a place in the sampled array (one given back earlier, or the next one after the last) and writes it there; the image it replaces waits like a removed one;
  - a `Write` with the same size and format copies into the same image; the tracker puts the barrier after the reads of the earlier frames;
  - the pixels of all writes of a frame go into `ui pixels`, each from an offset aligned to 16 bytes: the slice is reserved for all of them, each is written at its offset and copied with `copy_to_image`, then its image is stated as read by graphics;
  - `Remove` takes the image out; after `frames_in_flight` frames it is destroyed and its place given back;
  - the places start right after the texture store's, at the place the renderer gives.
- A frame without draw calls stops after the images. Otherwise the feature writes the vertices, the indices and a `UiDraw { image, mode }` per draw call (`Texture` with the place of its image; `Solid` without an image or when the image is unknown), states the indices as an index buffer and fills `UiPushConstants` with the vertices, the draws and the place of the sampler. It records `create`, `push_constants`, `begin` with the target loaded and stored, the viewport over the target, the pipeline and the index buffer, then per draw call a scissor (its clip, or the whole target) and `draw_indexed` with `first_instance` set to its number.
- The vertex shader turns the position, from 0 to 1 over the target, into clip space (`* 2 - 1`), as the legacy shader did. The fragment shader returns the color for `Solid` and the color times the red channel of the image for `Texture`, as the legacy shader did: the glyph atlas is `R8Unorm`.
- `destroy` destroys the images, the waiting ones too, and the pipeline.
