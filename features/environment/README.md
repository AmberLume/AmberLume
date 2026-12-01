[← AmberLume](../../README.md)

# environment_feature

The environment of the frame: a feature of [`render_graph`](../../render_graph/README.md). Now it only clears the target image.

---

## Why

- **The main image starts here.** The feature clears the target every frame, before the others touch it.
- **Its own crate.** A feature depends only on what it uses (`render_graph`, `rhi`, `logger`), and the renderer imports it explicitly, so features do not pile up inside the renderer.

---

## How

```rust
graph.add(EnvironmentFeature::create(target));
```

- `create` takes the `VirtualImage` of the target.
- `execute` calls `clear`: a pass into the target with `LoadOp::Clear` and `StoreOp::Store`. The color follows the snapshot's time and cycles every 6 seconds, so it is visible that frames keep coming while the window is resized.
- `create` and `destroy` log the feature's lifetime.
