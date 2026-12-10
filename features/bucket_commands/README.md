[← AmberLume](../../README.md)

# bucket_commands_feature

Builds the indirect commands of a frame by buckets: a command per slot of the submesh table, and the entities that draw that submesh are its instances. A feature of [`render_graph`](../../render_graph/README.md); [`main_feature`](../main/README.md) draws what it writes.

---

## Why

- **For cards without an indirect count.** The renderer adds this feature when `PhysicalDevice::supports_draw_indirect_count` does not hold, as on MoltenVK, otherwise [`entity_commands_feature`](../entity_commands/README.md). Both write the same commands, draw count and draw submeshes.
- **The bound does not grow with the scene.** There are as many commands as slots in the submesh table, `ResourceBufferLimits::submeshes`. 300 entities of one mesh are one command with 300 instances. Without an indirect count, as on MoltenVK, the commands drawn are the slots, not the entities.
- **A counting sort.** The draw submeshes of a command's instances must lie in a row from its `first_instance`. One pass counts the instances of every slot, the next turns the counts into the start of each slot's range, the last puts every entity into the ranges of its submeshes.
- **Opaque only.** Transparent submeshes need a back-to-front order between meshes, which buckets do not keep; they will go through a list of their own, as in legacy.

---

## How

```rust
let bucket_commands = BucketCommandsFeature::<R>::create(&device, graph.buffer_slice_scope(), settings.compute_group_size, limits.submeshes, settings.draws, reader, entities, meshes, submeshes, commands, draw_count, draw_submeshes)?;
graph.add(bucket_commands);
```

- `create` reads `shaders/bucket_commands/bucket_commands.shader` and builds three compute pipelines from it, one per entry point: `count_instances`, `build_commands`, `write_draw_submeshes`. The two passes over entities get `compute_group_size` as specialization constant 0, the shader's `GROUP_SIZE`, and are dispatched by it; `build_commands` runs in one thread. A failed pipeline destroys the ones made before it. Then it makes its own `cursors` slice in the GPU-only heap from the scope it gets: the cursors live only between the second and the third pass, so nobody outside the feature sees them.
- `execute` writes an `Entity` per entity of the snapshot into `entities` (the CPU-to-GPU heap) and reserves in the GPU-only heap: a command and a cursor per slot, the draw count, and `draws` draw submeshes. It zeroes the commands with `fill` and fills the draw count with the number of slots: every slot is drawn, an empty one has no instances.
- `count_instances`, a thread per entity: `InterlockedAdd` of 1 to `instance_count` of the command of every submesh of its mesh.
- `build_commands`, one thread: walks the slots in order. A slot's `first_instance` and cursor are the sum of the counts before it; a slot with instances takes the index range and the vertex offset of its submesh, an empty one gets zeros. The counts are clamped to the reserved draw submeshes.
- `write_draw_submeshes`, a thread per entity: for every submesh takes the next place of its slot's range from the cursor and writes a `DrawSubmesh` with the entity and the submesh there.
- Barriers are stated with `access` before every dispatch: the second pass waits for the counts of the first, the third for the ranges of the second.
- `destroy` destroys the three pipelines.
