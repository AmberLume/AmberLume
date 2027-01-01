[← AmberLume](../../README.md)

# frame_staging_feature

The data of a frame that many features read: a feature of [`render_graph`](../../render_graph/README.md), as legacy `FrameStagingPass`. Now it writes the camera and the scene.

---

## Why

- **Once a frame, for every reader.** The view-projection is built once, on the CPU, and the depth prepass and `main` read the same record by its address, so their clip positions match to the bit. `main` reads the camera's position and the sun of `scene` the same way.
- **Only what has a reader.** `Camera` holds the view-projection and its inverse, the position and the near and far planes, `Scene` the sun: its direction, color and intensity from the snapshot. The inverse and the planes came with the cascades of the shadows, which split the camera's frustum. The rest of legacy `CameraGPU` and `SceneGPU` (the previous view-projection, the jitter, the IBL intensity, the time) comes with the features that read it.
- **Before its readers.** A slice of the CPU-to-GPU heap gets its place when it is written, so the renderer adds this feature first.

---

## How

```rust
let camera = graph.buffer_slice_scope().get_cpu_to_gpu_placeholder("camera");
let scene = graph.buffer_slice_scope().get_cpu_to_gpu_placeholder("scene");

graph.add(FrameStagingFeature::create(depth, camera, scene));
```

- `create` takes `depth`, whose size the view-projection is built for, and the `camera` and `scene` slices.
- `execute` builds a `Camera` from `render::view_projection` of the snapshot's camera for the size of `depth`, the camera's position and its near and far planes (`Camera::create` inverts the view-projection itself), and a `Scene` from the snapshot's `global_shadows_direction`, `global_shadows_color` and `global_shadows_intensity`, and writes their bytes into `camera` and `scene`. The readers state their reads with `access`.
- `create` and `destroy` log the feature's lifetime.
