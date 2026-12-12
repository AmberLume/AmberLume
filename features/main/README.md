[← AmberLume](../../README.md)

# main_feature

Draws the models of a frame into the target: a color by normal, no light yet, against the depth [`depth_prepass_feature`](../depth_prepass/README.md) wrote. A feature of [`render_graph`](../../render_graph/README.md); it draws the indirect commands one of the command features wrote.

---

## Why

- **One draw call for the scene.** The GPU builds the commands, and `draw_indexed_indirect_count` draws them; the CPU does not know the submeshes of an entity.
- **Indifferent to how the commands were built.** [`entity_commands_feature`](../entity_commands/README.md) and [`bucket_commands_feature`](../bucket_commands/README.md) fill the same `DrawList`, so the feature reads only it. The bound of the draw is the size of the commands slice, so it follows whichever feature reserved it.
- **An instance finds its entity.** `SV_VulkanInstanceID` is `first_instance` plus the instance, the place of its `DrawSubmesh` record: the record gives the entity, the entity its transform.
- **Depth comes from the prepass.** The pass tests against the prepass's depth and writes none, as legacy main does, so only the nearest surface of a pixel is shaded.
- **The camera rides in push constants.** For now the shaders need only its view-projection; a buffer comes with more data. It comes from `render::view_projection`, as the prepass's does, and the clip position is computed with the same expression, so the depth of a surface matches the prepass's to the bit.

---

## How

```rust
graph.add(MainFeature::<R>::create(&device, &settings.formats, reader, target, depth, entities, positions, normal_tangents, indices, draw_list)?);
```

- `create` reads `shaders/main/main.shader` and builds the pipeline: vertex and fragment entry points `main`, one color target of `formats.target` and depth of `formats.depth`, the depth with test and no write, `GreaterOrEqual` for reverse-z, back faces culled, counter-clockwise front, no blending, the push constants of `MainPushConstants`.
- `execute` takes the view-projection of the snapshot's camera for the target's size from `render::view_projection`.
- It states the reads with `access` before the pass: the commands and the draw count as indirect, the draw submeshes, the entities and the vertex streams as graphics reads, the indices as an index buffer.
- The pass loads the target, which the environment cleared, and loads the depth the prepass stored; the depth is not stored again. Viewport and scissor cover the target. It binds the pipeline, pushes the view-projection and the addresses of the entities, the draw submeshes, the positions and the normals, binds the indices, and draws with `draw_indexed_indirect_count` up to the commands slice's size.
- The vertex shader reads the position and the normal by `SV_VulkanVertexID`, which already includes the command's vertex offset; the fragment shader writes the normal in world space, mapped to 0..1.
- `destroy` destroys the pipeline.
