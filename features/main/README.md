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
let main = MainFeature::<R>::create(&device, graph, &settings.formats, reader, target, depth, shadow, samplers.linear_clamp(), camera, scene, entities, submeshes, materials, positions, normal_tangents, uvs, indices, draw_list)?;
graph.add(main);
```

- `create` reads `shaders/main.shader` and builds the pipeline: vertex and fragment entry points `main`, one color target of `formats.target` and depth of `formats.depth`, the depth with test and no write, `GreaterOrEqual` for reverse-z, back faces culled, counter-clockwise front, no blending, the push constants of `MainPushConstants`. It takes the graph to make the slice of its time marks in the GPU-to-CPU heap, `main timestamps`.
- `execute` measures how long the pass took on the GPU. Its marks are the fields of `MainTimestamps` (`data/main_timestamps.rs`), a `Pod` record of the RHI's `TimestampField`s: `start` and `end`. It reads the record the frame slot wrote last time with `context.readback_scope.get` before it writes anything; a slot that has not been through a frame yet has nothing to read. Then it reserves the slice for the record and binds it in the readback scope. Right before the pass it writes a `Top` mark into `start` with `context.timeline_scope.write`, naming the field by a closure, `|timestamps| &timestamps.start`, and after the pass a `Bottom` mark into `end`. Another mark is another field and another `write`. The scope knows only moments: which two bound a span is the feature's to say. The time of the record it read goes into the pass's metric scope, next to `execute`, the time the CPU took to record the pass: it turns the ticks of both marks into milliseconds with `context.timeline_scope.milliseconds` and pushes their difference as the `Timestamp` node `gpu execute`.
- `execute` states the reads of the draw with `access` before the pass: the commands and the draw count as indirect, the indices as an index buffer, and the shadow picture as an image the fragment shader reads; its sampled place goes into the push constants as `shadow`. The camera, the scene, the entities, the draw submeshes, the submeshes, the materials, the positions, the normals with tangents and the uvs go into `MainPushConstants` as slices, with the place of its sampler; the pass's `push_constants` before `begin` states them as graphics reads and pushes their addresses.
- The pass loads the target, which the environment cleared, and loads the depth the prepass stored; the depth is not stored again. Viewport and scissor cover the target. It binds the pipeline, binds the indices, and draws with `draw_indexed_indirect_count` up to the commands slice's size.
- The vertex shader is legacy `mesh_surface_vertex` without the jitter and the previous frame: it reads the position and the normal with its tangent by `SV_VulkanVertexID`, which already includes the command's vertex offset, and the uv from the submesh's own uv range, `uv_offset + vertex - vertex_offset`. It moves the position into the world, the normal by the entity's `normal_matrix` and the tangent by its transform, makes the tangent orthogonal to the normal and the bitangent from their cross product and the tangent's sign, and hands the TBN, the uv, the world position and the material's index to the fragment shader. The clip position is computed with the prepass's expression.
- The fragment shader takes the material and its surface, as legacy `sample_material_surface`: the three textures with the sampler whose place `create` got and the push constants carry (`samplers[push_constants.sampler]`, the textures through `NonUniformResourceIndex`), the albedo times `base_color_factor`, the normal from the normal map through the TBN, the roughness and the metallic from the green and blue of ORM times their factors, the roughness no lower than `PBR_MIN_ROUGHNESS`. A `MASK` material below its `alpha_cutoff` is discarded. The light is legacy's direct light of the sun: `pbr_direct` (GGX, Smith, Schlick) times `sun_irradiance`, which fades the sun out under the horizon, times the shadow. The shadow is the picture [`cascade_shadows_feature`](../cascade_shadows/README.md) wrote for this frame, 0 in shadow and 1 in the sun, read with `Load` at the pixel, as legacy main reads its shadow factor. Legacy's switches `shadow_enabled` and `shadow_colored` are not ported: no setting turns the shadows off yet, and colored shadows come with ray tracing. It is `[earlydepthstencil]`, as legacy main.
- Only what is read is ported. There is no ambient light: the IBL comes next, and until then the sides away from the sun are black. The occlusion of ORM waits for the ambient light too, the jitter and the mip bias for FSR. The modules lie beside the shader in `assets/shaders/`: `pbr.slang`, `sun.slang`, `material.slang`; `math.slang` (`PI`, `normal_matrix`) is the shared one of [`gpu_layout`](../../gpu_layout/README.md).
- `destroy` destroys the pipeline.
