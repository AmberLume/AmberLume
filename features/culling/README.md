[← AmberLume](../../README.md)

# culling_feature

Culls the submeshes of a frame by the frustum of a view and builds the indirect commands of the rest, as legacy culling does. Two features of [`render_graph`](../../render_graph/README.md), one per kind of card: `EntityCommandsFeature` and `BucketCommandsFeature`. The renderer puts the one the card takes once for every view: for the camera, whose list [`depth_prepass_feature`](../depth_prepass/README.md) and [`main_feature`](../main/README.md) draw, and for each cascade of the sun's shadows, whose list that cascade's shadow map is drawn from.

---

## Why

- **One crate, two features.** Both cull the same way and fill the same `DrawList`: the commands, the draw count and the draw submeshes. They differ in how the commands are laid out, which the card decides: the renderer adds `EntityCommandsFeature` when `PhysicalDevice::supports_draw_indirect_count` holds, otherwise `BucketCommandsFeature`, as on MoltenVK. Their shaders share one module, `culling.slang`.
- **Frustum culling as in legacy.** A submesh whose box lies outside the view's frustum is not drawn. The test is legacy's: the submesh's box moved into the world by the entity's transform, against the six planes of a `CullingView`. Occlusion by Hi-Z comes later, once the RHI has images for the pyramid.
- **A view per feature, and the view comes from outside.** A feature culls by one view and fills one list. It gets a slice of `CullingView`s and the number of its view in it: the camera's slice holds one view, written by [`frame_staging_feature`](../frame_staging/README.md), the cascades' slice holds a view per cascade, written on the GPU by [`cascade_shadows_feature`](../cascade_shadows/README.md), and every cascade has a feature of its own with its number. So one implementation serves the camera and every cascade, a cascade being a view like the camera, as bevy runs its culling pass once per view. Each use gets its name, which is the name of its metric scope; the features of the cascades share one.
- **A list holds only what its view sees.** A box outside the view gets no draw, so the pass that draws a list throws nothing away: what reaches the vertex shader is drawn. Legacy culls all the cascades in one pass and gives a draw the mask of the cascades that see it, because one multiview pass draws them all and each view drops the draws of the others in the vertex shader. Here every cascade is drawn by its own pass, so it has its own list.
- **The entities are not the feature's.** Both uses read the same `entities` slice, so it is written once, by the frame staging feature, and the features only count the snapshot's entities to size their dispatch.

### EntityCommandsFeature

- **A command per entity and submesh.** Every visible submesh of every entity takes the next slot from an atomic counter and gets its own command with one instance. The counter is the draw count `draw_indexed_indirect_count` reads.
- **The bound is free here.** Commands, the draw count and draw submeshes are sized for `RenderSettings::draws`. The GPU draws up to the draw count it wrote, so the rest of the bound costs nothing; without the count every command up to the bound would be drawn, which is why the feature is not used there.

### BucketCommandsFeature

- **The bound does not grow with the scene.** There are as many commands as slots in the submesh table, `ResourceBufferLimits::submeshes`. 300 entities of one mesh are one command with 300 instances. Without an indirect count the commands drawn are the slots, not the entities.
- **A counting sort.** The draw submeshes of a command's instances must lie in a row from its `first_instance`. The first pass tests every submesh once; a visible one goes into a list of visible submeshes and takes its number in the slot from the slot's count. The next pass turns the counts into the start of each slot's range, the last puts every listed submesh at its slot's start plus its number.
- **Visibility is decided once.** The same test in two passes would run in two pipelines, and the Vulkan spec does not promise the same float result there: a driver may fuse a multiply and an add in one and not the other, MoltenVK compiles with fast math. A box on a plane could be counted and then not written, leaving a stale record in the range. With the list the third pass only reads what the first one decided.
- **Opaque only.** Transparent submeshes need a back-to-front order between meshes, which buckets do not keep; they will go through a list of their own, as in legacy.

---

## How

```rust
let entity_commands = EntityCommandsFeature::<R>::create(&device, graph, "camera commands feature", settings.compute_group_size, settings.draws, 0, reader, camera_culling_view, entities, meshes, submeshes, submesh_bounds, materials, draw_list)?;
graph.add(entity_commands);

let bucket_commands = BucketCommandsFeature::<R>::create(&device, graph, "cascade commands feature", settings.compute_group_size, limits.submeshes, settings.draws, cascade_index, reader, cascade_culling_views, entities, meshes, submeshes, submesh_bounds, materials, shadow_draw_list)?;
graph.add(bucket_commands);
```

- The shaders lie in `assets/shaders/`: `entity_commands.shader`, `bucket_commands.shader` and the module they share, `culling.slang`. In it `is_opaque` takes the submeshes of the main list by their material's alpha mode, `OPAQUE` and `MASK`, as legacy's main `CullRequest` accepts them, `transform_aabb` moves a box by a transform, and `is_visible` tests a box against a `CullingView` by its corner farthest along each plane's normal. A submesh of a `BLEND` material is skipped before its bounds are read: it will go through the transparent list.
- `create` of both takes the name of this use, which `name()` gives back, the slice of views and `view_index`, the number of this feature's view in it, beside the slices of the entities, the mesh table and the list to fill. The shader reads that one view once, before it walks the submeshes. Nothing of a frame is written on the CPU: `execute` takes the number of entities from the snapshot, and the views and the entities are already in their slices.
- Both measure how long their pass took on the GPU, as [`main_feature`](../main/README.md) does. The marks are the fields of `CullingTimestamps` (`data/culling_timestamps.rs`), a `Pod` record of the RHI's `TimestampField`s both features share, as they share `CullingMetrics`: `start` and `end`. Each feature makes the slice of the record in `create`, `culling timestamps` in the GPU-to-CPU heap. In `execute` it reads the record the frame slot wrote last time, after the counts of `CullingMetrics`, then reserves the slice and binds it in the readback scope. Right before the pass it writes a `Top` mark into `start` with `context.timeline_scope.write`, and after the pass a `Bottom` mark into `end`. The time between the two marks of the record it read, in milliseconds, goes into the pass's metric scope next to `execute`, as the `Timestamp` node `gpu execute`. The fills come before `start`, so they are not in the time; the three dispatches of buckets lie between one pair of marks.

### EntityCommandsFeature

- `create` reads `shaders/entity_commands.shader` and builds its compute pipeline, entry point `main`, with `compute_group_size` as specialization constant 0, the shader's `GROUP_SIZE`.
- `execute` reserves `commands`, `draw_count` and `draw_submeshes` in the GPU-only heap for `draws` draws and zeroes the commands and the draw count with `fill`, so the commands past the draw count are empty.
- One dispatch, a thread per entity, `compute_group_size` to a group: the feature divides the entities by it. For each submesh of its mesh that passes the test it takes a slot from the draw count and writes there a command (`instance_count` 1, `first_instance` the slot) and a `DrawSubmesh` with the entity and the submesh. A slot past the capacity stops the thread.
- The slices go into `EntityCommandsPushConstants`, and `push_constants` before the dispatch states their barriers: the views, the entities, the mesh table, the submeshes, their bounds and the materials are read, the commands, the draw count, the draw submeshes and the metrics are written.
- The shader counts what it did into `CullingMetrics`, a record of this crate both features share (`culling.slang` and its mirror in Rust): a slice of the GPU-to-CPU heap the feature makes in `create`, reserves every frame and binds in the readback scope by hand, so its place is remembered. Before that, since the binding writes over the place that is read, it asks the readback scope, by the slice's handle, for the `CullingMetrics` written when this frame slot was used last, and pushes `rendered` and `culled` into its metric scope; in the first frames there is nothing to read and nothing is pushed. The counts are: `culled` for a submesh that fails the test, `rendered` for one that got a command. The graph zeroes that heap before the features, so the counts are of one frame.
- `destroy` destroys the pipeline.

### BucketCommandsFeature

- `create` reads `shaders/bucket_commands.shader` and builds three compute pipelines from it, one per entry point: `count_instances`, `build_commands`, `write_draw_submeshes`. The two passes over entities get `compute_group_size` as specialization constant 0, the shader's `GROUP_SIZE`, and are dispatched by it; `build_commands` runs in one thread. A failed pipeline destroys the ones made before it. Then it makes its own slices from the buffer slice scope of the graph it gets: `visible_submeshes` and `visible_count` in the GPU-only heap, which live only between the first and the third pass.
- `execute` reserves in the GPU-only heap a command per slot, `draws` visible submeshes and their count, the draw count, and `draws` draw submeshes. It zeroes the commands and the visible count with `fill` and fills the draw count with the number of slots: every slot is drawn, an empty one has no instances.
- `count_instances`, a thread per entity: for every submesh of its mesh that passes the test it takes a place in the list from `visible_count`; past `draws` the list is full and the thread stops. Then `InterlockedAdd` of 1 to `instance_count` of its command gives the count before it, its number in the slot, and the list gets `{entity, submesh, number}`. Only listed submeshes are counted, so the counts never add up past `draws`.
- `build_commands`, one thread: walks the slots in order. A slot's `first_instance` is the sum of the counts before it; a slot with instances takes the index range and the vertex offset of its submesh, an empty one gets zeros.
- `write_draw_submeshes`, a thread per place of the list: only the GPU knows the list's length, so it is dispatched for all `draws` places, and the threads past `visible_count` stop. Each writes a `DrawSubmesh` with the entity and the submesh at its slot's `first_instance` plus its number. It runs no test and reads no entities or meshes.
- `count_instances` also counts into `CullingMetrics`, as the other feature does: `culled` for a submesh that fails the test, `rendered` for one that took a place in the list. The slice is the feature's own, in the GPU-to-CPU heap, reserved and bound in the readback scope every frame and zeroed by the graph, and it is read and logged the same way.
- The slices go into `BucketCommandsPushConstants`, one for the three passes, and `push_constants` before every dispatch states their barriers: the views, the entities, the mesh table, the submeshes, their bounds and the materials are read; the commands, the list, its count and the draw submeshes are written, since a pass of the shader writes them, so every pass waits for the writes of the one before.
- `destroy` destroys the three pipelines.
