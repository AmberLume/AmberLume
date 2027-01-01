[← AmberLume](../../README.md)

# cascade_shadows_feature

The shadows of the sun by cascaded shadow maps, ported from the legacy renderer step by step. Features of [`render_graph`](../../render_graph/README.md), one per legacy pass. The first is here: `DepthReduceFeature`, which finds the farthest depth of a frame; the cascades, their culling, the maps and the shadow picture come with the next steps.

---

## Why

- **The legacy path, whole.** Legacy draws the shadows of the sun in five passes: the farthest depth, the cascades, their culling, the shadow maps and the screen picture of the shadow. They are ported as they are, a feature per pass, in this one crate; ray-traced shadows will be another crate.
- **Cascades cover only what is seen.** The cascades split the distance from the near plane to the farthest visible point, not to the far plane, so their texels are not spent on what nobody sees (sample distribution shadow maps). That point is found on the GPU, from the depth of the very frame, and the next pass reads it in the same frame: nothing comes back to the CPU and nothing lags.
- **Depth is read as any image of the graph.** `DepthReduceFeature` is the first reader of one: the depth has a place among the sampled images of the bindless set, the image's record says which, and the shader finds the depth by that number.
- **What the renderer has no setting for yet is a value in the code.** Legacy takes the step of the search from its shadow limits. The shader keeps the parameter, and the feature writes 1 into it until the settings of the shadows come.

---

## How

```rust
let depth_reduce = DepthReduceFeature::<R>::create(device, graph, reader, depth, depth_reduce_result)?;
graph.add(depth_reduce);
```

- `create` reads `shaders/depth_reduce.shader` and builds the compute pipeline, entry point `main`. It gets the `VirtualImage` of the depth and the slice of the result, made by the renderer in the GPU-only heap since the next feature reads it, and takes the graph to make the slice of its time marks in the GPU-to-CPU heap, `depth reduce timestamps`.
- `execute` reserves the slice for a `DepthReduceResult` (`data/depth_reduce_result.rs`), one `farthest_depth_bits`, and fills it with the bits of 1.0: the depth is reverse-z, so the farthest point has the least depth, and the search is a minimum that starts from the nearest value.
- It takes the depth's record from the image scope once and asks it for everything: the image of the RHI, whose size it reads and which it states as read by a compute shader with `Image::access`, and the sampled place, `depth.sampled()`. The place goes into `DepthReducePushConstants` with the depth's size and the step, beside the result slice; the pass's `push_constants` states the slice as written.
- One compute pass, one dispatch over the depth in groups of 16 by 16, each thread taking the pixel at its number times the step. A thread reads its pixel with `Load`; a pixel nothing was drawn to, depth 0, does not count. A group takes the minimum of its threads in shared memory and one thread of it writes that into the result with `InterlockedMin`, so a group touches the result once.
- The time of the pass on the GPU is measured as in the other features: the marks are the fields of `DepthReduceTimestamps` (`data/depth_reduce_timestamps.rs`), a `Top` mark into `start` right before the pass and a `Bottom` mark into `end` after it, and the time between the marks the frame slot wrote last time goes into the pass's metric scope as `gpu execute`, next to `execute`. The fill comes before `start`, so it is not in the time.
- `destroy` destroys the pipeline.

| Shader file | What it is |
|---|---|
| `depth_reduce.shader` | The compute shader of the search |
| `depth_reduce_push_constants.slang` | Its push constants: `result`, `depth`, `depth_width`, `depth_height`, `stride` |
| `cascade_shadows.slang` | The records the shaders of the crate share; now `DepthReduceResult` |
