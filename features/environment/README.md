[← AmberLume](../../README.md)

# environment_feature

The environment of the frame: the sky of the legacy renderer, drawn where no model is. A feature of [`render_graph`](../../render_graph/README.md).

---

## Why

- **The sky is legacy's, with its constants.** The pass and its shaders are ported whole, so the sky looks as it does there: a gradient from the zenith to the horizon that follows the height of the sun (day, sunset, night), the ground below the horizon darkened, the stars at night and the disk of the sun with its glow.
- **The time of day is the sun.** Nothing else sets it: the shader takes the direction of the sun from the `scene` record and reads the day, the sunset and the night from its height. The time in that record only makes the stars twinkle.
- **The main image starts here.** The pass clears the target and draws the sky into the pixels the depth prepass left empty; [`main_feature`](../main/README.md) draws the models over it.
- **Its own crate.** A feature depends only on what it uses, and the renderer imports it explicitly, so features do not pile up inside the renderer.

---

## How

```rust
let environment = EnvironmentFeature::<R>::create(&device, graph, &settings.formats, reader, target, depth, scene, camera)?;
graph.add(environment);
```

- `create` reads `shaders/environment.shader` and builds the pipeline as legacy's: the vertex and the fragment stage, both `main`, one color target of `formats.target` without blending, the depth of `formats.depth` tested with `GreaterOrEqual` and not written, no culling. It gets the `VirtualImage`s of the target and the depth and the slices `scene` and `camera`, and makes the slice of its time marks in the GPU-to-CPU heap, `environment timestamps`.
- `execute` draws one pass: the target cleared to black and stored, the depth loaded and stored. Viewport and scissor cover the target. It binds the pipeline and draws three vertices with `Pass::draw`; there are no vertex and no index buffers. `EnvironmentPushConstants` carries the two slices, and the pass's `push_constants` before `begin` states them as read.
- The vertex shader makes the triangle that covers the screen from the vertex's number, at depth 0, the far plane of reverse-z. So the depth test passes only where the prepass drew nothing, and the sky costs nothing under the models.
- The fragment shader turns the pixel into a direction in the world with the camera's inverse view-projection (`view_ray_direction`) and returns `procedural_sky` plus `procedural_sun` of `sky.slang` for that direction, the direction towards the sun and the time.
- `sky.slang` is legacy's module, unchanged. `procedural_sky` blends the zenith and the horizon colors of day and night by the sun's height, turns the horizon orange towards the sun at sunset, adds the stars at night and darkens what lies below the horizon. `sky_stars` puts a star into about half of the cells of a grid over the sphere and makes it twinkle by the time. `procedural_sun` adds the glow at sunset, the halo by day and the disk, 18 times brighter than white.
- What differs from legacy's pass: it does not write the velocity, which nothing reads yet. The helpers legacy keeps in shared modules, the fullscreen triangle and `view_ray_direction`, lie in the shader itself while it is their only user.
- The legacy picture goes through bloom and the tonemap after the sky. They are not ported yet, so the values above 1, the disk of the sun and its halo, clip in the target.
- `execute` measures how long the pass took on the GPU, as [`main_feature`](../main/README.md) does. Its marks are the fields of `EnvironmentTimestamps` (`data/environment_timestamps.rs`), a `Pod` record of the RHI's `TimestampField`s: `start` and `end`. It reads the record the frame slot wrote last time with `context.readback_scope.get`, then reserves the slice for the record and binds it in the readback scope. Right before the pass it writes a `Top` mark into `start` with `context.timeline_scope.write`, and after the pass a `Bottom` mark into `end`. The time between the two marks of the record it read, in milliseconds, goes into the pass's metric scope, `environment pass`, next to `execute`, as the `Timestamp` node `gpu execute`.
- `destroy` destroys the pipeline.

| Shader file | What it is |
|---|---|
| `environment.shader` | The vertex and the fragment shader of the sky |
| `environment_push_constants.slang` | Its push constants: `scene`, `camera` |
| `sky.slang` | Legacy's sky: `procedural_sky`, `procedural_sun`, `sky_stars` and their helpers |
