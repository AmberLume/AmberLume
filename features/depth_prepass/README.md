[← AmberLume](../../README.md)

# depth_prepass_feature

Draws the depth of a frame's models before anything shades them, as legacy `DepthPrepass` does. A feature of [`render_graph`](../../render_graph/README.md); it draws the indirect commands one of the command features wrote, and [`main_feature`](../main/README.md) draws the same commands against its depth.

---

## Why

- **Depth first, shading once.** The prepass writes the depth of the nearest surfaces, so the main pass shades a pixel only where its surface is the nearest one, as in legacy. The passes that need the depth before shading (Hi-Z, AO, shadows) will read it.
- **Its own shader and data set.** The prepass reads only positions: one vertex stage, no fragment stage, no color targets.
- **Only the depth for now.** Legacy writes the normals and the velocity here too; they come back with their first reader (AO, temporal filters, FSR2), together with the previous frame's data the velocity needs.
- **The same projection as `main`.** Both read the view-projection from the `camera` slice that [`FrameStagingFeature`](../frame_staging/README.md) writes once a frame, and compute the clip position with the same expression, so the depth test of `main` meets the prepass's depth to the bit.

---

## How

```rust
graph.add(DepthPrepassFeature::<R>::create(&device, &settings.formats, reader, depth, camera, entities, positions, indices, draw_list)?);
```

- `create` reads `shaders/depth_prepass.shader` and builds the pipeline: one vertex stage `main`, no color targets, depth of `formats.depth` with test and write, `Greater` for reverse-z, back faces culled, counter-clockwise front, the push constants of `DepthPrepassPushConstants`.
- `execute` states the reads of the draw with `access` before the pass: the commands and the draw count as indirect, the indices as an index buffer. The camera, the entities, the draw submeshes and the positions go into `DepthPrepassPushConstants` as slices; the pass's `push_constants` before `begin` states them as graphics reads and pushes their addresses.
- The pass clears the depth to 0 (reverse-z far) and stores it. Viewport and scissor cover the depth image. It binds the pipeline, binds the indices, and draws with `draw_indexed_indirect_count` up to the commands slice's size.
- The vertex shader finds the entity through the `DrawSubmesh` record of its instance and transforms the position by the entity's transform and the camera's view-projection.
- `destroy` destroys the pipeline.
