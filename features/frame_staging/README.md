[← AmberLume](../../README.md)

# frame_staging_feature

The data of a frame that many features read: a feature of [`render_graph`](../../render_graph/README.md), as legacy `FrameStagingPass`. Now it writes the camera, the scene, the entities and the camera's culling view.

---

## Why

- **Once a frame, for every reader.** The view-projection is built once, on the CPU, and the depth prepass and `main` read the same record by its address, so their clip positions match to the bit. `main` reads the camera's position and the sun of `scene` the same way.
- **Only what has a reader.** `Camera` holds the view-projection and its inverse, the position and the near and far planes, `Scene` the sun: its direction, color and intensity from the snapshot, and the snapshot's time, by which the stars of the sky twinkle. The inverse and the planes came with the cascades of the shadows, which split the camera's frustum. The rest of legacy `CameraGPU` and `SceneGPU` (the previous view-projection, the jitter, the IBL intensity) comes with the features that read it.
- **The entities and the camera's view are written here, not by the culling.** The culling is put once for the camera and once for every cascade of the shadows, and all of them read the same entities, so a slice several features would write is written once, here, as legacy's frame staging does. The camera's `CullingView` is built from the same view-projection as the `Camera` record.
- **Before its readers.** A slice of the CPU-to-GPU heap gets its place when it is written, so the renderer adds this feature first.

---

## How

```rust
let camera = graph.buffer_slice_scope().get_cpu_to_gpu_placeholder("camera");
let scene = graph.buffer_slice_scope().get_cpu_to_gpu_placeholder("scene");
let entities = graph.buffer_slice_scope().get_cpu_to_gpu_placeholder("entities");
let camera_culling_view = graph.buffer_slice_scope().get_cpu_to_gpu_placeholder("camera culling view");

graph.add(FrameStagingFeature::create(depth, camera, scene, entities, camera_culling_view));
```

- `create` takes `depth`, whose size the view-projection is built for, and the four slices it writes: `camera`, `scene`, `entities` and the culling view.
- `execute` builds a `Camera` from `render::view_projection` of the snapshot's camera for the size of `depth`, the camera's position and its near and far planes (`Camera::create` inverts the view-projection itself), and a `Scene` from the snapshot's `global_shadows_direction`, `global_shadows_color` and `global_shadows_intensity`, and writes their bytes into `camera` and `scene`. It writes an `Entity` per entity of the snapshot, its transform and its mesh, into `entities`, and a `CullingView` of the camera's view-projection, the one of the `Camera` record, into the culling view. The readers state their reads with `access`.
- `create` and `destroy` log the feature's lifetime.
