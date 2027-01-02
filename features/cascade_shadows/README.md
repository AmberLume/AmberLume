[← AmberLume](../../README.md)

# cascade_shadows_feature

The shadows of the sun by cascaded shadow maps, ported from the legacy renderer step by step. Features of [`render_graph`](../../render_graph/README.md), one per legacy pass. Four are here: `DepthReduceFeature`, which finds the farthest depth of a frame, `CascadeComputeFeature`, which fits the cascades to it, `CascadeShadowsFeature`, which draws the shadow maps, and `ShadowResolveFeature`, which turns them into the picture of the shadow on the screen. The culling of the cascades is not this crate's: it is the command feature of [`culling_feature`](../culling/README.md), put once per cascade with that cascade's culling view. The last step, the main pass multiplying the sun by that picture, is the main feature's.

---

## Why

- **The legacy path, whole.** Legacy draws the shadows of the sun in five passes: the farthest depth, the cascades, their culling, the shadow maps and the screen picture of the shadow. They are ported as they are, a feature per pass, in this one crate; ray-traced shadows will be another crate.
- **Cascades cover only what is seen.** The cascades split the distance from the near plane to the farthest visible point, not to the far plane, so their texels are not spent on what nobody sees (sample distribution shadow maps). That point is found on the GPU, from the depth of the very frame, and the cascades are fitted on the GPU right after, in the same frame: nothing comes back to the CPU and nothing lags.
- **Depth is read as any image of the graph.** `DepthReduceFeature` is the first reader of one: the depth has a place among the sampled images of the bindless set, the image's record says which, and the shader finds the depth by that number.
- **A layer and a pass per cascade, no multiview.** Legacy draws all the cascades in one multiview pass, into the layers of one image. Not every API has multiview, so the RHI has none. The image is the same, one with a layer per cascade, and a pass draws into a layer of it: every cascade has its own layer and its own list of draws, and `CascadeShadowsFeature` draws a pass per cascade, the list into the layer. The shader that reads the shadows gets the image whole and picks a cascade by the number of its layer, as legacy's does. Legacy's one list holds the draws of all the cascades, and each view drops the draws of the others in the vertex shader by a mask; here a list holds only what its cascade sees, so the shader only moves the vertices, with the number of the cascade in a push constant where legacy reads the view index.
- **The settings are legacy's.** `DepthReduceFeature`, `CascadeComputeFeature` and `ShadowResolveFeature` get the `ShadowSettings` of [`render`](../../render/README.md) whole and keep a copy: how many cascades, how far, the side of a map, the biases and the filter of the shadow picture, the split, the extension towards the sun, the step of the depth search. The engine fills them from legacy's shadow limits, so a platform keeps its numbers.
- **What the cascades came out as is told.** The ranges and the radius of every cascade and the distance they were fitted to go into the metrics: the shader writes them beside the cascades, and the feature reads them when the frame slot comes around.

---

## How

```rust
let depth_reduce = DepthReduceFeature::<R>::create(device, graph, &settings.shadows, reader, depth, depth_reduce_result)?;
graph.add(depth_reduce);

let cascade_compute = CascadeComputeFeature::<R>::create(
    device,
    graph,
    &settings.shadows,
    reader,
    scene,
    camera,
    depth_reduce_result,
    cascade_culling_views,
    shadow_cascades,
)?;
graph.add(cascade_compute);

let cascade_shadows = CascadeShadowsFeature::<R>::create(
    device,
    graph,
    &settings.formats,
    reader,
    shadow_maps,
    entities,
    positions,
    indices,
    shadow_cascades,
    shadow_draw_lists,
)?;
graph.add(cascade_shadows);

let shadow_resolve = ShadowResolveFeature::<R>::create(
    device,
    graph,
    &settings.shadows,
    reader,
    depth,
    normal,
    shadow_maps,
    shadow,
    samplers.shadow(),
    scene,
    camera,
    shadow_cascades,
)?;
graph.add(shadow_resolve);
```

The slices the features hand to one another are made by the renderer in the GPU-only heap: `depth reduce result`, `cascade culling views` and `shadow cascades`. A slice only one feature uses it makes itself, so every `create` takes the graph. The maps are the renderer's too: `shadow maps`, one depth image in `RenderFormats::shadow_map` with a layer per cascade, `resolution` texels on a side. So is `shadow`, the picture of the shadow on the screen: an image the target's size in `RenderFormats::shadow`, and the sampler the maps are read with. The `DrawList`s of the cascades come from the command features of the cascades, one per cascade, which stand between `CascadeComputeFeature` and `CascadeShadowsFeature`.

### `DepthReduceFeature`

- `create` reads `shaders/depth_reduce.shader` and builds the compute pipeline, entry point `main`. It gets the `VirtualImage` of the depth and the slice of the result, and makes the slice of its time marks in the GPU-to-CPU heap, `depth reduce timestamps`.
- `execute` reserves the slice for a `DepthReduceResult` (`data/depth_reduce_result.rs`), one `farthest_depth_bits`, and fills it with the bits of 1.0: the depth is reverse-z, so the farthest point has the least depth, and the search is a minimum that starts from the nearest value.
- It takes the depth's record from the image scope once and asks it for everything: the size, `depth.size()`, the statement that a compute shader reads the image, `depth.access`, and the sampled place, `depth.sampled()`. The place goes into `DepthReducePushConstants` with the depth's size and the step, `z_far_sample_stride` of the settings, beside the result slice; the pass's `push_constants` states the slice as written.
- One compute pass, one dispatch over the depth in groups of 16 by 16, each thread taking the pixel at its number times the step. A thread reads its pixel with `Load`; a pixel nothing was drawn to, depth 0, does not count. A group takes the minimum of its threads in shared memory and one thread of it writes that into the result with `InterlockedMin`, so a group touches the result once.

### `CascadeComputeFeature`

- `create` reads `shaders/cascade_compute.shader` and builds the compute pipeline with the number of cascades as its specialization constant, the size of the one group. It gets the slices of the scene, the camera, the farthest depth, the culling views and the cascades, and makes two of its own in the GPU-to-CPU heap: `cascade statistics` and `cascade compute timestamps`.
- `execute` reserves a `CullingView` of [`gpu_layout`](../../gpu_layout/README.md), a `ShadowCascade` (`data/shadow_cascade.rs`) and a `CascadeStatistics` (`data/cascade_statistics.rs`) per cascade, and binds the statistics in the readback scope. The slices and the settings go into `CascadeComputePushConstants`; the pass's `push_constants` states the reads and the writes.
- One compute pass, one dispatch of one group, a thread per cascade. A thread does what legacy's does:
  - the distance to fit is the farthest depth turned into a distance along the view (`linear_view_z` of `cascade_shadows.slang`), no farther than `max_distance`; a frame with nothing drawn, or a point nearer than a tenth of a meter past the near plane, falls back to `max_distance`;
  - its range is a piece of that distance, split between even and logarithmic by `split_lambda`; the first cascade starts at the near plane and the last ends at the distance exactly;
  - it cuts the camera's frustum at its range, from the corners the inverse view-projection gives, and takes the sphere around the piece, the radius rounded up to a whole meter, so the cascade keeps its size while the camera turns;
  - it looks along the sun at that sphere, snaps the center to a texel of a map of `resolution`, so the shadows do not swim as the camera moves, and takes an orthographic projection of the sphere stretched towards the sun by `shadow_caster_extension`, for the casters that stand outside the view;
  - it writes the cascade: the view-projection, the end of its range as `split` and the radius; the six planes of the view-projection, normalized, as the cascade's `CullingView`; and its statistics.
- Before it writes anything `execute` reads the statistics the frame slot wrote last time with `ReadbackScope::get_array` and puts them into the feature's metric scope: `z max`, the distance the cascades were fitted to, and a scope per cascade, `cascade 0` and on, with `range start`, `range end` and `radius`.

### `CascadeShadowsFeature`

- `create` reads `shaders/cascade_shadows.shader` and builds the graphics pipeline as legacy's: a vertex stage alone, entry point `main`, no color, the depth in `formats.shadow_map`, back faces culled, the depth bias on with 1.5 constant and 2.0 by slope, the depth tested and written with `LessOrEqual`. The maps are not reverse-z: a cascade's projection puts its near plane at depth 0, so a map is cleared to 1.0 and the caster nearest to the sun wins. It gets the `VirtualImage` of the maps, the slices of the entities, the positions, the indices and the cascades, and the `DrawList`s of the cascades as a list in the cascades' order, and makes the slice of its time marks in the GPU-to-CPU heap, `cascade shadows timestamps`. How many cascades there are it takes from the image's layers and the lists, which the renderer makes from the same count.
- `execute` takes the record of the maps and the slices, states the indices as read as indices, and draws a pass per cascade, a layer of the maps and its list together: it walks the record's `layers()` beside the lists. A pass takes the slices of its list and states the commands and the draw count as read by indirect draws; its depth attachment holds the layer itself, cleared to 1.0 and stored; the viewport and the scissor are the whole map; the draws are the cascade's list, by `draw_indexed_indirect_count`. `CascadeShadowsPushConstants` carries the list's draw submeshes, the entities, the positions, the cascades and `cascade_index`, the number of the cascade; the pass's `push_constants` states the reads.
- The vertex shader moves a vertex by its entity's transform and the cascade's view-projection, the cascade taken by `cascade_index` where legacy reads the view index. Legacy's test of the draw's cascade mask is not here: the list holds only what the cascade sees.

### `ShadowResolveFeature`

- `create` reads `shaders/shadow_resolve.shader` and builds the compute pipeline, entry point `main`. It gets the `VirtualImage`s of the depth, the normal, the shadow maps and the shadow picture, the place of the shadow sampler, and the slices of the scene, the camera and the cascades; it keeps the settings and makes the slice of its time marks in the GPU-to-CPU heap, `shadow resolve timestamps`.
- `execute` takes the four records and states how the shader uses each image with `access`: the depth, the normal and the maps are read, the shadow picture is written. `ShadowResolvePushConstants` carries the three slices, the sampled places of the depth, the normal and the maps, the storage place of the picture's only mip, `shadow.storage(0, 0)`, the place of the sampler, and the numbers: `cascade_count`, the filter and the biases from the settings, and `frame_index`, the frame's number.
- One compute pass, one dispatch over the picture in groups of 16 by 16, a thread per pixel. A thread does what legacy's does:
  - a pixel nothing was drawn to, depth 0, is lit: 1.0;
  - the world position comes from the depth and the inverse view-projection (`world_position_from_depth`), the normal from the normal image, the distance along the view from the depth (`linear_view_z`);
  - the cascade is the first whose `split` lies farther than that distance;
  - the point is moved along the normal by `normal_bias`, the more the more the surface turns from the sun, and towards the sun by `bias`;
  - `sample_cascade` projects it with the cascade's view-projection and compares its depth with the map: the maps are one image, read through `texture_arrays` with the number of the cascade as the layer, and the sampler compares. Outside the map the point is lit. With a filter it takes `pcf_sample_count` samples, 16 at most, on a Vogel disk `pcf_world_radius` wide in the world, each compared with the depth the receiver's plane has there, which the normal gives; the disk is turned by noise over the pixels and by the frame's number;
  - within `cascade_blend_range` of the end of its cascade the result fades into the next cascade's;
  - the result, from 0 in shadow to 1 in the sun, is written into the picture.
- The frame's number is the real one, as in legacy, so the filter's pattern turns every frame. Legacy relies on a temporal filter after it to gather the frames; there is none here yet, so the edges of the shadows flicker until one comes.
- What differs from legacy's shader: there is no jitter, as in the prepass and `main`; the number of cascades and the place of the sampler come in the push constants, where legacy reads the scene record and a constant.

### All

- The time of a pass on the GPU is measured as in the other features: the marks are the fields of `DepthReduceTimestamps`, `CascadeComputeTimestamps`, `CascadeShadowsTimestamps` and `ShadowResolveTimestamps` in `data/`, a `Top` mark into `start` right before the pass and a `Bottom` mark into `end` after it (for the maps one pair around all the cascades' passes, so the time is of all the maps), and the time between the marks the frame slot wrote last time goes into the pass's metric scope as `gpu execute`, next to `execute`. The fill of the depth search comes before `start`, so it is not in the time.
- `destroy` destroys the pipeline.

| Shader file | What it is |
|---|---|
| `depth_reduce.shader` | The compute shader of the depth search |
| `depth_reduce_push_constants.slang` | Its push constants: `result`, `depth`, `depth_width`, `depth_height`, `stride` |
| `cascade_compute.shader` | The compute shader that fits the cascades |
| `cascade_compute_push_constants.slang` | Its push constants: `scene`, `camera`, `depth_reduce_result`, `culling_views`, `cascades`, `statistics`, `cascade_count`, `shadow_resolution`, `shadow_max_distance`, `split_lambda`, `shadow_caster_extension` |
| `cascade_shadows.shader` | The vertex shader of the shadow maps |
| `cascade_shadows_push_constants.slang` | Its push constants: `draw_submeshes`, `entities`, `positions`, `cascades`, `cascade_index` |
| `shadow_resolve.shader` | The compute shader of the shadow on the screen |
| `shadow_resolve_push_constants.slang` | Its push constants: `scene`, `camera`, `cascades`, `depth`, `normal`, `shadow_maps`, `shadow`, `sampler`, `cascade_count`, `shadow_pcf_sample_count`, `frame_index`, `shadow_bias`, `shadow_normal_bias`, `shadow_pcf_world_radius`, `shadow_cascade_blend_range` |
| `cascade_shadows.slang` | What the shaders of the crate share: the records `DepthReduceResult`, `ShadowCascade` and `CascadeStatistics`, `linear_view_z` and `world_position_from_depth` |
