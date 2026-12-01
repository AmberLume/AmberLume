[← AmberLume](../README.md)

# render

The interface between the engine and a renderer. Only the interface: no implementation and no GPU types.

---

## Why

- **The engine holds a renderer, not a GPU.** `AmberLume` tells the renderer what to prepare for and hands it frames. How the frame is drawn is the renderer's business.
- **One renderer for every API.** [`renderer`](../renderer/README.md) implements this trait once on top of [`rhi`](../rhi/README.md): Vulkan now; DX12, Metal and WebGPU as further backends.
- **The engine picks the backend.** The renderer is created with its backend's type, chosen by the engine at startup by a flag or by the build. It is not switched on the fly.
- **Nothing GPU-specific crosses.** The crate depends on no GPU crate: only `render_snapshot`, `surface`, `math` and `anyhow`. It builds for `wasm32`.

---

## How

The engine creates the renderer with the chosen backend and holds it as `Box<dyn Render>`:

```rust
renderer.attach(&surface)?;
renderer.render(FrameSnapshot { snapshot, terrain })?;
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
- **Without a surface** (before `attach` or after `detach`) the renderer keeps its state and `render` draws nothing.
- **A surface of zero size** (a minimized window) draws nothing until a `resize` to a non-zero size.
- **What the engine reports.** The engine reports surface, size and settings changes. Surface problems such as an out-of-date swapchain stay inside the renderer.

### Types

```rust
RenderSettings { present_mode, hdr, render_scale }
```

- `attach` takes `&Surface` from [`surface`](../surface/README.md), `resize` takes an `Extent2D` from `math`. The renderer hands the surface to its backend as is.
- `RenderSettings` holds only what every backend understands. Feature settings join when the features do. The renderer derives the backend's settings from them.
- `PresentMode`: `Fifo` (vsync), `Mailbox`, `Immediate`.

### Frame

```rust
FrameSnapshot { snapshot: RenderSnapshot, terrain: TerrainFrame }
```

- The types come from `render_snapshot`: entities, camera, light, debug lines, terrain requests and chunks.
- Picked entity and render statistics are not part of the interface. They come back through readbacks.
