[← AmberLume](../../README.md)

# depth_prepass_feature

Draws the depth and the world normals of a frame's models before anything shades them, as legacy `DepthPrepass` does. A feature of [`render_graph`](../../render_graph/README.md); it draws the indirect commands one of the command features wrote, and [`main_feature`](../main/README.md) draws the same commands against its depth.

---

## Why

- **Depth first, shading once.** The prepass writes the depth of the nearest surfaces, so the main pass shades a pixel only where its surface is the nearest one, as in legacy. The passes that need the depth before shading (Hi-Z, AO, shadows) will read it.
- **Its own shader and data set.** The prepass reads the positions and the normals: a vertex stage, and a fragment stage that writes one color target, the normal.
- **The normal, as in legacy; no velocity yet.** Legacy writes the normals and the velocity here. The normal is back with its first reader, the shadows of the sun, which move a point along it; the velocity comes back with its own (temporal filters, FSR2), together with the previous frame's data it needs.
- **The same projection as `main`.** Both read the view-projection from the `camera` slice that [`FrameStagingFeature`](../frame_staging/README.md) writes once a frame, and compute the clip position with the same expression, so the depth test of `main` meets the prepass's depth to the bit.

---

## How

```rust
let depth_prepass = DepthPrepassFeature::<R>::create(&device, graph, &settings.formats, reader, depth, normal, camera, entities, positions, normal_tangents, indices, draw_list)?;
graph.add(depth_prepass);
```

- `create` reads `shaders/depth_prepass.shader` and builds the pipeline: the vertex and the fragment stage, both `main`, one color target of `formats.normal` without blending, depth of `formats.depth` with test and write, `Greater` for reverse-z, back faces culled, counter-clockwise front, the push constants of `DepthPrepassPushConstants`. It takes the graph to make the slice of its time marks in the GPU-to-CPU heap, `depth prepass timestamps`.
- `execute` measures how long the pass took on the GPU, as [`main_feature`](../main/README.md) does. Its marks are the fields of `DepthPrepassTimestamps` (`data/depth_prepass_timestamps.rs`), a `Pod` record of the RHI's `TimestampField`s: `start` and `end`. It reads the record the frame slot wrote last time with `context.readback_scope.get`, then reserves the slice for the record and binds it in the readback scope. Right before the pass it writes a `Top` mark into `start` with `context.timeline_scope.write`, and after the pass a `Bottom` mark into `end`. The time between the two marks of the record it read, in milliseconds, goes into the pass's metric scope next to `execute`, as the `Timestamp` node `gpu execute`.
- `execute` states the reads of the draw with `access` before the pass: the commands and the draw count as indirect, the indices as an index buffer. The camera, the entities, the draw submeshes, the positions and the normals with their tangents go into `DepthPrepassPushConstants` as slices; the pass's `push_constants` before `begin` states them as graphics reads and pushes their addresses.
- The pass draws into `normal` and `depth` and stores both. The depth is cleared to 0 (reverse-z far). The normal is not cleared (`DontCare`), as legacy's graph leaves a target nobody wrote before: where nothing is drawn the depth is 0, and a reader skips such a pixel without reading its normal. Viewport and scissor cover the depth image. It binds the pipeline, binds the indices, and draws with `draw_indexed_indirect_count` up to the commands slice's size.
- The vertex shader finds the entity through the `DrawSubmesh` record of its instance, transforms the position by the entity's transform and the camera's view-projection, and moves the vertex's normal into the world by the entity's `normal_matrix`, from `math.slang` of [`gpu_layout`](../../gpu_layout/README.md). The fragment shader writes the interpolated normal, normalized, with 0 in alpha, as legacy's does. The jitter and the velocity of legacy's shader are not ported: nothing reads them yet.
- `destroy` destroys the pipeline.
