[← AmberLume](../README.md)

# render

The interface between the engine and a renderer. Only the interface: no implementation and no GPU types.

---

## Why

- **The engine holds a renderer, not a GPU.** `AmberLume` tells the renderer what to prepare for and hands it frames. How the frame is drawn is the renderer's business.
- **One renderer for every API.** [`renderer`](../renderer/README.md) implements this trait once on top of [`rhi`](../rhi/README.md): Vulkan now; DX12, Metal and WebGPU as further backends.
- **The engine picks the backend.** The renderer is created with its backend's type, chosen by the engine at startup by a flag or by the build. It is not switched on the fly.
- **Nothing GPU-specific crosses.** The crate depends on no GPU API: `render_snapshot`, `surface`, `math`, `bytemuck` and `anyhow`, and for the settings and the places of UI images `rhi`, `render_graph` and `resource_buffers`. It builds for `wasm32`.

---

## How

The engine creates the renderer with the chosen backend and holds it as `Box<dyn Render>`:

```rust
renderer.attach(&surface)?;
renderer.render(FrameSnapshot { frame_number, snapshot, terrain, ui }, &mut metric_scope)?;
renderer.write_metrics(&mut resource_metric_scope);
renderer.resize(size)?;
renderer.update_settings(settings)?;
renderer.detach()?;

renderer.destroy()?;
```

### `Render`

Three kinds of change, each with its own method and its own amount of work:

| Method | What changes | What the renderer rebuilds |
|---|---|---|
| `attach(surface)` / `detach()` | Where the frame is shown | The surface and the swapchain. Nodes and resources stay |
| `resize(size)` | The surface size | The swapchain and the resources sized from it. Nodes stay |
| `update_settings(settings)` | Settings: render scale, present mode, HDR | What the settings affect, keeping what it can |

- `render(frame, metric_scope)` takes one frame snapshot and draws it into the surface. What the renderer measures on the way goes into `metric_scope`, a scope of [`metric_store`](../metric_store/README.md) the engine opened for this render.
- `write_metrics(metric_scope)` puts into the scope what the renderer holds between frames: how full its resource stores and their allocators are. The engine calls it after a frame with a scope of another store than the frame's, so these numbers do not lie among the times of the frame.
- `destroy()` releases everything. Call it once, when the engine shuts down.
- **The renderer is its own state.** There is no separate render state outside it.
- **Without a surface** (before `attach` or after `detach`) the renderer keeps its state, and `render` is an error. `is_attached()` says whether it has one: the engine asks before a frame and, without a surface, does not draw, so the frame number does not move.
- **A surface of zero size** (a minimized window) draws nothing until a `resize` to a non-zero size.
- **What the engine reports.** The engine reports surface, size and settings changes. Surface problems such as an out-of-date swapchain stay inside the renderer.

### Types

```rust
RenderSettings { present_mode, hdr, render_scale, anisotropy, draws, compute_group_size, gpu_timestamp_count, rhi, graph, limits, images, formats, shadows }
RenderFormats { target, depth, normal, shadow_map, shadow }
ShadowSettings { cascade_count, max_distance, resolution, bias, normal_bias, pcf_sample_count, pcf_world_radius, cascade_blend_range, split_lambda, shadow_caster_extension, z_far_sample_stride }
```

- `attach` takes `&Surface` from [`surface`](../surface/README.md), `resize` takes an `Extent2D` from `math`. The renderer hands the surface to its backend as is.
- `RenderSettings` is all the settings of the renderer, one object: what every backend understands (`present_mode`, `hdr`, `render_scale`, `anisotropy`: the most anisotropic samples of the material sampler, a setting of graphics) and the settings of the crates the renderer is made of, each type from the crate that uses it: `rhi: RhiSettings` from `rhi`, `graph: GraphSettings` from `render_graph`, `limits: ResourceBufferLimits` from `resource_buffers`. Feature settings join when the features do: `draws` is how many draws, an entity with one of its submeshes each, a frame holds; the features that build the indirect commands size their buffers by it. `compute_group_size` is how many threads a compute group of those features takes; it reaches their shaders as a specialization constant. `gpu_timestamp_count` is how many time marks the features of a frame may take together: the size of the renderer's timeline scope.
- `images: ImageCounts` is how many images the engine has, beside `limits`, how many resources lie in the buffers. The type comes from `render_graph`, the lowest crate that counts places from it, but the object is the engine's, not a setting of the graph: the renderer hands it to the graph whole. It names the counts in the order of their places in the bindless set: `textures`, the textures of the store, which come first among the sampled images; `sampled`, the images of the graph a shader samples, which come after them; `storage`, the images of the graph a shader writes. Nothing else says a place or a size: the engine counts them from this one object in order. The texture store holds `textures`, the graph's sampled places begin at the offset `textures` and count `sampled`, its storage places begin at zero and count `storage`, and the arrays of the bindless set are as long as the sums, `textures + sampled` and `storage`.
- `formats: RenderFormats` is this crate's own type: the renderer and the features that read it all depend on it. It holds the formats of the images the renderer describes, written once, by the engine: `target`, the image the frame is shown in, `depth`, the depth of the scene, `normal`, its world normals, `shadow_map`, the depth of the sun's shadow maps, which the engine takes from legacy's shadow limits, and `shadow`, the sun's shadow on the screen. The renderer describes its images with them and asks the target for `target`; a feature that builds a pipeline gets the whole object and takes the format of its image's role. The pipelines are built before the target's size is known, when there is no physical image to ask, so the format comes from here, as the pipelines of UE take theirs from `FSceneTexturesConfig`.
- `shadows: ShadowSettings` is this crate's own type too: the settings of the sun's cascaded shadows, which several features of [`cascade_shadows_feature`](../features/cascade_shadows/README.md) read, each getting the whole object. The names are the ones of legacy `ShadowMapParams`, and the engine fills them from it, so they differ by platform as in legacy. It holds what has a reader: `cascade_count`, how many cascades; `max_distance`, how far from the camera the shadows reach at most; `resolution`, the side of a cascade's map in texels, which the cascades snap to; `split_lambda`, how much the split of the distance leans from even to logarithmic; `shadow_caster_extension`, how far towards the sun beyond a cascade its casters are still taken; `z_far_sample_stride`, the step of the search for the farthest depth. The picture of the shadow on the screen reads five more: `bias`, how far a point is moved towards the sun before it is looked up in a map; `normal_bias`, how far along its normal, the more the more the surface turns from the sun; `pcf_sample_count` and `pcf_world_radius`, how many samples the filter takes and how wide in the world it spreads them; `cascade_blend_range`, the part of a cascade's range over which it fades into the next. The format of the maps is in `RenderFormats`.
- `PresentMode`: `Fifo` (vsync), `Mailbox`, `Immediate`.

### Frame

```rust
FrameSnapshot { frame_number: u64, snapshot: RenderSnapshot, terrain: TerrainFrame, ui: UiFrame }
UiFrame { indices: Vec<u32>, vertices: Vec<UiVertex>, draw_calls: Vec<UiDrawCall> }
UiDrawCall { index_count: u32, index_offset: u32, vertex_offset: u32, clip: Option<ClipArea>, paint: UiPaint }
UiPaint::Color | UiPaint::Image { place: SampledImageIndex } | UiPaint::Text { place: SampledImageIndex }
```

- `frame_number` is the one count of frames: the engine takes it from its frame counter for every frame it sends, one by one, without skips; a frame that failed to draw still moves it. Whatever keeps something per frame in flight takes its slot as `frame_number % frames_in_flight`; nothing in the renderer counts frames itself.
- The types come from `render_snapshot`: entities, camera, light, debug lines, terrain requests and chunks.
- `ui` is what the UI draws, without the UI library: vertices (`UiVertex`: the position from 0 to 1 over the target, texture coordinates and a color), indices, and draw calls in the order they are drawn: a range of indices, the offset of the vertices, a clip in pixels or none, and what the triangles are painted with. `UiPaint::Color` is the color of the vertices alone, `Image` the color times an image, `Text` the color times the coverage of a glyph atlas, its red channel. The place of an image is its place in the sampled array: the images of the UI are textures of the texture store, so the frame carries no pixels. The engine's `ui` builds the frame from yakui and puts the images of yakui into the texture store.
- `view_projection(camera, size)` is the view-projection of the frame's camera for a target of that size, as legacy builds it: `look_at_rh` along the camera's forward, `perspective_rh` with far and near swapped for reverse-z, Y flipped for Vulkan. Every feature that draws the scene takes it from here, so all of them project the same way: the main pass tests against the depth prepass's depth, which needs the same clip positions to the bit.
- Picked entity and render statistics are not part of the interface. They come back through readbacks.
