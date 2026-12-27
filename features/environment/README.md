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
let environment = EnvironmentFeature::create(graph, target);
graph.add(environment);
```

- `create` takes the graph and the `VirtualImage` of the target. From the graph it makes the slice of its time marks in the GPU-to-CPU heap, `environment timestamps`.
- `execute` calls `clear`: a pass into the target with `LoadOp::Clear` and `StoreOp::Store`. The color follows the snapshot's time and cycles every 6 seconds, so it is visible that frames keep coming while the window is resized.
- `clear` measures how long the pass took on the GPU, as [`main_feature`](../main/README.md) does. Its marks are the fields of `EnvironmentTimestamps` (`data/environment_timestamps.rs`), a `Pod` record of the RHI's `TimestampField`s: `start` and `end`. It reads the record the frame slot wrote last time with `context.readback_scope.get`, then reserves the slice for the record and binds it in the readback scope. Right before the pass it writes a `Top` mark into `start` with `context.timeline_scope.write`, and after the pass a `Bottom` mark into `end`. The time between the two marks of the record it read, in milliseconds, goes into the pass's metric scope next to `execute`, as the `Timestamp` node `gpu execute`.
- `create` and `destroy` log the feature's lifetime.
