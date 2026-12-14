[← AmberLume](../../README.md)

# main_feature

Draws the models of a frame into the target: a color by normal, no light yet, against the depth [`depth_prepass_feature`](../depth_prepass/README.md) wrote. A feature of [`render_graph`](../../render_graph/README.md); it draws the indirect commands one of the command features wrote.

---

## Why

- **One draw call for the scene.** The GPU builds the commands, and `draw_indexed_indirect_count` draws them; the CPU does not know the submeshes of an entity.
- **Indifferent to how the commands were built.** `EntityCommandsFeature` and `BucketCommandsFeature` of [`culling_feature`](../culling/README.md) fill the same `DrawList`, so the feature reads only it. The bound of the draw is the size of the commands slice, so it follows whichever feature reserved it.
- **An instance finds its entity.** `SV_VulkanInstanceID` is `first_instance` plus the instance, the place of its `DrawSubmesh` record: the record gives the entity, the entity its transform.
- **Depth comes from the prepass.** The pass tests against the prepass's depth and writes none, as legacy main does, so only the nearest surface of a pixel is shaded.
- **The camera comes from the frame.** [`FrameStagingFeature`](../frame_staging/README.md) writes it once a frame into the `camera` slice, and the shaders read it by its address, as the prepass's do: the clip position is computed with the same expression, so the depth of a surface matches the prepass's to the bit.

---

## How

```rust
graph.add(MainFeature::<R>::create(&device, &settings.formats, reader, target, depth, samplers.linear_clamp(), camera, entities, submeshes, materials, positions, uvs, indices, draw_list)?);
```

- `create` reads `shaders/main.shader` and builds the pipeline: vertex and fragment entry points `main`, one color target of `formats.target` and depth of `formats.depth`, the depth with test and no write, `GreaterOrEqual` for reverse-z, back faces culled, counter-clockwise front, no blending, the push constants of `MainPushConstants`.
- `execute` states the reads with `access` before the pass: the commands and the draw count as indirect, the camera, the draw submeshes, the entities, the submeshes, the materials and the vertex streams as graphics reads, the indices as an index buffer.
- The pass loads the target, which the environment cleared, and loads the depth the prepass stored; the depth is not stored again. Viewport and scissor cover the target. It binds the pipeline, pushes the addresses of the camera, the entities, the draw submeshes, the submeshes, the materials, the positions and the uvs and the place of its sampler, binds the indices, and draws with `draw_indexed_indirect_count` up to the commands slice's size.
- The vertex shader reads the position by `SV_VulkanVertexID`, which already includes the command's vertex offset, and the uv from the submesh's own uv range: `uv_offset + vertex - vertex_offset`, as legacy does. It hands the material's index to the fragment shader unchanged.
- The fragment shader takes the material, samples its color texture with the sampler whose place `create` got and the push constants carry (`samplers[push_constants.sampler]`, the texture through `NonUniformResourceIndex`) and multiplies it by `base_color_factor`. A `MASK` material below its `alpha_cutoff` is discarded. The color is written as it is, without light: the sun, the normal map, ORM and PBR come next, and with them the normals the shaders do not read yet.
- `destroy` destroys the pipeline.
