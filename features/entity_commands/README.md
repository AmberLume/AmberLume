[← AmberLume](../../README.md)

# entity_commands_feature

Builds the indirect commands of a frame as legacy culling does: a command per entity and submesh. A feature of [`render_graph`](../../render_graph/README.md); [`main_feature`](../main/README.md) draws what it writes.

---

## Why

- **Only where the GPU stops at a count.** The renderer adds this feature when `PhysicalDevice::supports_draw_indirect_count` holds, otherwise [`bucket_commands_feature`](../bucket_commands/README.md). Both write the same commands, draw count and draw submeshes.
- **A command per entity and submesh.** Every submesh of every entity takes the next slot from an atomic counter and gets its own command with one instance. The counter is the draw count `draw_indexed_indirect_count` reads.
- **The bound is free here.** Commands, the draw count and draw submeshes are sized for `RenderSettings::draws`. The GPU draws up to the draw count it wrote, so the rest of the bound costs nothing; without the count every command up to the bound would be drawn, which is why the feature is not used there.
- **No culling yet.** Every entity is drawn; culling comes as its own step into the same pass.

---

## How

```rust
graph.add(EntityCommandsFeature::<R>::create(&device, settings.compute_group_size, settings.draws, reader, entities, meshes, submeshes, commands, draw_count, draw_submeshes)?);
```

- `create` reads `shaders/entity_commands/entity_commands.shader` from the reader and builds its compute pipeline, entry point `main`, with `compute_group_size` as specialization constant 0, the shader's `GROUP_SIZE`.
- `execute` writes an `Entity` per entity of the snapshot into `entities` (the CPU-to-GPU heap), reserves `commands`, `draw_count` and `draw_submeshes` in the GPU-only heap for `draws` draws and zeroes the commands and the draw count with `fill`, so the commands past the draw count are empty.
- One dispatch, a thread per entity, `compute_group_size` to a group: the feature divides the entities by it. For each submesh of its mesh it takes a slot from the draw count and writes there a command (`instance_count` 1, `first_instance` the slot) and a `DrawSubmesh` with the entity and the submesh. A slot past the capacity stops the thread.
- Barriers are stated with `access` before the dispatch: the entities, the mesh table and the submeshes are read, the commands, the draw count and the draw submeshes are written.
- `destroy` destroys the pipeline.
