[← AmberLume](../README.md)

# render

The interface between the engine and a renderer. Only the interface: no implementation and no GPU types.

---

## Why

- **The engine holds a renderer, not a GPU.** `AmberLume` tells the renderer what to prepare for and hands it frames. How the frame is drawn is the renderer's business.
- **One renderer for every API.** [`renderer`](../renderer/README.md) implements this trait once on top of [`rhi`](../rhi/README.md): Vulkan now; DX12, Metal and WebGPU as further backends.
- **The engine picks the backend.** The renderer is created with its backend's type, chosen by the engine at startup by a flag or by the build. It is not switched on the fly.
- **Nothing GPU-specific crosses.** The crate depends on no GPU API: `render_snapshot`, `surface`, `math` and `anyhow`, and for the settings `rhi`, `render_graph` and `resource_buffers`. It builds for `wasm32`.

---

## How

The engine creates the renderer with the chosen backend and holds it as `Box<dyn Render>`:

```rust
renderer.attach(&surface)?;
renderer.render(FrameSnapshot { frame_number, snapshot, terrain })?;
renderer.resize(size)?;
renderer.update_settings(settings)?;
renderer.detach()?;

renderer.destroy()?;
```

### `Render`

Three kinds of change, each with its own method and its own amount of work:

| Method | What changes | What the renderer rebuilds |
|---|---|---|
| `attach(surface)` / `detach()` | Where the frame is shown | The surface and the swapchain. Nodes and resources stay |
| `resize(size)` | The surface size | The swapchain and the resources sized from it. Nodes stay |
| `update_settings(settings)` | Settings: render scale, present mode, HDR | What the settings affect, keeping what it can |

- `render(frame)` takes one frame snapshot and draws it into the surface.
- `destroy()` releases everything. Call it once, when the engine shuts down.
- **The renderer is its own state.** There is no separate render state outside it.
- **Without a surface** (before `attach` or after `detach`) the renderer keeps its state, and `render` is an error. `is_attached()` says whether it has one: the engine asks before a frame and, without a surface, does not draw, so the frame number does not move.
- **A surface of zero size** (a minimized window) draws nothing until a `resize` to a non-zero size.
- **What the engine reports.** The engine reports surface, size and settings changes. Surface problems such as an out-of-date swapchain stay inside the renderer.

### Types

```rust
RenderSettings { present_mode, hdr, render_scale, draws, compute_group_size, rhi, graph, limits }
```

- `attach` takes `&Surface` from [`surface`](../surface/README.md), `resize` takes an `Extent2D` from `math`. The renderer hands the surface to its backend as is.
- `RenderSettings` is all the settings of the renderer, one object: what every backend understands (`present_mode`, `hdr`, `render_scale`) and the settings of the crates the renderer is made of, each type from the crate that uses it: `rhi: RhiSettings` from `rhi`, `graph: GraphSettings` from `render_graph`, `limits: ResourceBufferLimits` from `resource_buffers`. Feature settings join when the features do: `draws` is how many draws, an entity with one of its submeshes each, a frame holds; the features that build the indirect commands size their buffers by it. `compute_group_size` is how many threads a compute group of those features takes; it reaches their shaders as a specialization constant.
- `PresentMode`: `Fifo` (vsync), `Mailbox`, `Immediate`.

### Frame

```rust
FrameSnapshot { frame_number: u64, snapshot: RenderSnapshot, terrain: TerrainFrame }
```

- `frame_number` is the one count of frames: the engine takes it from its frame counter for every frame it sends, one by one, without skips; a frame that failed to draw still moves it. Whatever keeps something per frame in flight takes its slot as `frame_number % frames_in_flight`; nothing in the renderer counts frames itself.
- The types come from `render_snapshot`: entities, camera, light, debug lines, terrain requests and chunks.
- Picked entity and render statistics are not part of the interface. They come back through readbacks.
