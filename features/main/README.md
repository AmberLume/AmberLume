[← AmberLume](../../README.md)

# main_feature

Draws the models of a frame into the target: depth and a color by normal, no light yet. A feature of [`render_graph`](../../render_graph/README.md); it draws the indirect commands one of the command features wrote.

---

## Why

- **One draw call for the scene.** The GPU builds the commands, and `draw_indexed_indirect_count` draws them; the CPU does not know the submeshes of an entity.
- **Indifferent to how the commands were built.** [`entity_commands_feature`](../entity_commands/README.md) and [`bucket_commands_feature`](../bucket_commands/README.md) write the same commands, draw count and draw submeshes, so the feature reads only them. The bound of the draw is the size of the commands slice, so it follows whichever feature reserved it.
- **An instance finds its entity.** `SV_VulkanInstanceID` is `first_instance` plus the instance, the place of its `DrawSubmesh` record: the record gives the entity, the entity its transform.
- **The camera rides in push constants.** For now the shaders need only its view-projection; a buffer comes with more data.

---

## How

```rust
graph.add(MainFeature::<R>::create(&device, target_format, reader, target, depth, entities, draw_submeshes, positions, normal_tangents, indices, commands, draw_count)?);
```

- `create` reads `shaders/main/main.shader` and builds the pipeline: vertex and fragment entry points `main`, one color target of `target_format`, `D32Float` depth with test and write, `GreaterOrEqual` for reverse-z, back faces culled, counter-clockwise front, no blending, the push constants of `MainPushConstants`.
- `execute` builds the view-projection from the snapshot's camera and the target's size as legacy does: `look_at_rh` along the camera's forward, `perspective_rh` with far and near swapped for reverse-z, and Y flipped for Vulkan.
- It states the reads with `access` before the pass: the commands and the draw count as indirect, the draw submeshes, the entities and the vertex streams as graphics reads, the indices as an index buffer.
- The pass loads the target, which the environment cleared, and clears the depth to 0; the depth is not stored. Viewport and scissor cover the target. It binds the pipeline, pushes the view-projection and the addresses of the entities, the draw submeshes, the positions and the normals, binds the indices, and draws with `draw_indexed_indirect_count` up to the commands slice's size.
- The vertex shader reads the position and the normal by `SV_VulkanVertexID`, which already includes the command's vertex offset; the fragment shader writes the normal in world space, mapped to 0..1.
- `destroy` destroys the pipeline.
