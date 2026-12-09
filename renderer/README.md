[← AmberLume](../README.md)

# renderer

The renderer: implements `render::Render` on top of [`rhi`](../rhi/README.md), once for every backend. A frame runs the render graph; right now its only feature clears the image.

---

## Why

- **One renderer for every API.** `Renderer<R: Rhi>` is written once; the engine picks the backend and keeps it as a `Box<dyn Render>`: `Renderer::<VulkanRhi>`.
- **The card is picked once.** `create` takes a card from the RHI, a discrete one over the others, and makes the device and the frame ring on it. They live as long as the renderer.
- **Only the target lives with the surface.** `attach` builds the render surface, checks that the card can show frames on it and creates the target; `detach` destroys the target with its render surface. The renderer and its device survive a detach, so a surface can be attached again at runtime: the same window, another one, or a headless one later. Without a target `is_attached()` returns false, and `render` fails: the frame's number would be spent without a slot.
- **The renderer does not know what the surface is.** It hands the `Surface` to the backend as is and keeps it nowhere; a window or headless is decided by whoever builds it.
- **The frame is a graph of features.** `create` builds a [`render_graph`](../render_graph/README.md) once, with its frame heap from `settings.graph`: it imports the target image, keeps its handle and adds [`environment_feature`](../features/environment/README.md) with it. It also creates `main`, the image the frame will be drawn into: the target's size, `Rgba8UnormSrgb`, no HDR. Nothing draws into it yet: the environment clears the target until postprocessing brings `main` to the target. Every frame it begins the graph's buffer slice scope with the frame's number, gives the image scope the device and the target's size, binds a duplicate of the target's image to the handle and runs the graph with the command buffer and the snapshot.
- **The renderer owns the shared resource buffers.** [`ResourceBuffers`](../resource_buffers/README.md) keeps the originals of the GPU buffers that several users share, such as the vertices and indices of models and of terrain. The renderer owns it because not every user of a buffer is a resource backend. The type lives in its own crate, below the renderer and the backends, so a backend takes the holder whole and picks its buffers. The renderer creates it in `create`, after the graph, from `settings.limits`.
- **Meshes come through a GPU store.** The engine makes the mesh `Store` and gives the renderer a duplicate of it and the resource reader in `create`. The renderer puts them into a [`GpuStore`](../gpu_stores/README.md) with two threads and a `MeshBackend` on the resource buffers with duplicates of the direct storage and of the atomic writes; the GPU store subscribes to the store's orders itself. Once a frame it calls `update` with the frame's number.

---

## How

```rust
let mut render: Box<dyn Render> = Box::new(Renderer::<VulkanRhi>::create(settings, reader, meshes)?);
render.attach(&surface)?;
render.resize(size)?;
render.render(frame)?;
render.detach()?;
render.destroy()?;
```

- A frame takes the slot of its number from the frame ring and updates the GPU store with the number, then takes the target's image; no image skips the frame, and its number is spent anyway. It begins the command buffer, flushes the atomic writes into it before anything of the frame reads, runs the graph with the frame's context, submits and presents; the pass and `submit` move the image between states inside the backend.
- `update_settings` does nothing yet: the target gets `PresentSettings::default()`.
- `destroy` detaches the surface, then destroys the graph with its features, images and frame heap, the GPU store with its threads and backend, the atomic writes with what is still queued, the resource buffers, the frame ring, the direct storage, the device, the card and the RHI.
- The engine creates it when `EngineSettings::render_kind` is `Vulkan`, with `RenderSettings` made next to the RHI settings: `Fifo`, no HDR, scale 1, a frame heap of 4 MB and the resource buffer limits from the legacy resource limits. It creates the mesh `Store` before the renderer and destroys it after; the desktop app sets that from `AMBERLUME_RENDER=vulkan` and attaches a `Surface::Window` of its window. The engine draws a frame only while `is_attached()`, with the number it takes from its frame counter right before `render`.
