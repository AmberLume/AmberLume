[← AmberLume](../../README.md)

# frame_staging_feature

The data of a frame that many features read: a feature of [`render_graph`](../../render_graph/README.md), as legacy `FrameStagingPass`. Now it writes the camera.

---

## Why

- **Once a frame, for every reader.** The view-projection is built once, on the CPU, and the depth prepass and `main` read the same record by its address, so their clip positions match to the bit.
- **Only what has a reader.** The record holds the view-projection alone. The camera's position, the sun and the rest of legacy `CameraGPU` and `SceneGPU` come with the features that read them.
- **Before its readers.** A slice of the CPU-to-GPU heap gets its place when it is written, so the renderer adds this feature first.

---

## How

```rust
let camera = graph.buffer_slice_scope().get_cpu_to_gpu_placeholder("camera");

graph.add(FrameStagingFeature::create(depth, camera));
```

- `create` takes `depth`, whose size the view-projection is built for, and the `camera` slice.
- `execute` builds a `Camera` from `render::view_projection` of the snapshot's camera for the size of `depth` and writes its bytes into `camera`. The readers state their reads with `access`.
- `create` and `destroy` log the feature's lifetime.
