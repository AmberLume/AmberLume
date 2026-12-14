[← AmberLume](../README.md)

# renderer

The renderer: implements `render::Render` on top of [`rhi`](../rhi/README.md), once for every backend. A frame runs the render graph; right now its only feature clears the image.

---

## Why

- **One renderer for every API.** `Renderer<R: Rhi>` is written once; the engine picks the backend and keeps it as a `Box<dyn Render>`: `Renderer::<VulkanRhi>`.
- **The card is picked once.** `create` takes a card from the RHI, a discrete one over the others, and makes the device with `settings.rhi`, the bindless set and the frame ring on it. They live as long as the renderer.
- **Images and samplers reach shaders through one bindless set.** The renderer makes it right after the device and binds it to every frame's command buffer once, right after `begin`, before the atomic writes are flushed; every pipeline shares the device's layout, so it stays bound for the whole frame.
- **Only the target lives with the surface.** `attach` builds the render surface, checks that the card can show frames on it and creates the target; `detach` destroys the target with its render surface. The renderer and its device survive a detach, so a surface can be attached again at runtime: the same window, another one, or a headless one later. Without a target `is_attached()` returns false, and `render` fails: the frame's number would be spent without a slot.
- **The renderer does not know what the surface is.** It hands the `Surface` to the backend as is and keeps it nowhere; a window or headless is decided by whoever builds it.
- **The frame is a graph of features.** `create` builds a [`render_graph`](../render_graph/README.md) once, with its heaps from `settings.graph`: it imports the target image and keeps its handle; [`environment_feature`](../features/environment/README.md) gets it in `add_features`. Every frame it begins the graph's buffer slice scope with the frame's number, gives the image scope the device and the target's size, binds a duplicate of the target's image to the handle and runs the graph with the command buffer and the snapshot.
- **The renderer owns the shared resource buffers.** [`ResourceBuffers`](../resource_buffers/README.md) keeps the originals of the GPU buffers that several users share, such as the vertices and indices of models and of terrain. The renderer owns it because not every user of a buffer is a resource backend. The type lives in its own crate, below the renderer and the backends, so a backend takes the holder whole and picks its buffers. The renderer creates it in `create`, after the graph, from `settings.limits`.
- **Models are drawn by three features after the environment.** All features are added in one place, `add_features`, which `create` calls after the resource buffers. It imports the resource buffers the shaders read into the graph's buffer slice scope (the mesh table, submeshes and their bounds, indices, positions, normals and tangents) and makes the slices of a frame: `camera` and `entities` in the CPU-to-GPU heap, `commands`, `draw_count` and `draw_submeshes` in the GPU-only heap. These three make the `DrawList` the features share, and with `camera` and `entities` they are all the slices made here; a slice only one feature uses, as the culling view of a command feature or the list of visible submeshes of buckets, that feature makes itself. It also makes `depth`, an image the target's size in `settings.formats.depth`. First it adds [`frame_staging_feature`](../features/frame_staging/README.md), which writes `camera` once a frame for the readers after it, then the environment, then one of two features that build the indirect commands, picked by what the card supports, [`depth_prepass_feature`](../features/depth_prepass/README.md), which draws them into the depth, and [`main_feature`](../features/main/README.md), which draws them again against that depth:
  - `EntityCommandsFeature` of [`culling_feature`](../features/culling/README.md), where `supports_draw_indirect_count` holds: a command per entity and submesh, as legacy culling builds them; the GPU stops at the draw count, so the bound, `settings.draws`, costs nothing;
  - `BucketCommandsFeature` of the same crate otherwise, as on MoltenVK: a command per slot of the submesh table, the entities that draw it are its instances; every slot is drawn, so the commands do not grow with the scene.

  The choice is a fact of the card, not a setting: a card without the count would draw every command up to the bound.

  Both cull the submeshes by the camera's frustum, as legacy does. They get the submesh bounds and `depth`, whose size the view-projection of the drawing features is built for, and take the graph to make their own culling view.

  Both fill the same `DrawList`, so the prepass and `main` draw from either. `add_features` adds the features one after another and returns the first error with `?`; `create` checks its result once, and on an error destroys the graph with the features already added, the resource buffers and everything made before them.
- **The formats come with the settings.** The pipelines are built in `create`, before any target exists and before its size is known, so they cannot take a format from an image: the scope creates a transient image only once it has the size, and the target's image is bound for one frame. The engine writes the formats once, in `settings.formats`. `add_features` describes `depth` with `depth` and hands the whole `RenderFormats` to the prepass and `main`; each takes the format of its image's role. The renderer keeps it for `attach`, which asks the target for `target` only, so the target either takes it or fails with `TargetError::Unsupported`.
- **Meshes, materials and textures come through GPU stores.** The engine makes the three `Store`s and gives the renderer duplicates of them and the resource reader in `create`. The renderer puts each into a [`GpuStore`](../gpu_stores/README.md) with two threads and its backend: `TextureBackend` with duplicates of the device, the direct storage and the bindless set; `MaterialBackend` on the table of materials with the atomic writes and a duplicate of the texture store; `MeshBackend` on the resource buffers with the direct storage, the atomic writes and a duplicate of the material store. A mesh loads its materials and a material its textures from those stores; each GPU store subscribes to its store's orders itself. Once a frame the renderer calls `update` with the frame's number on the meshes, the materials and the textures.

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
- `update_settings` does nothing yet: the target gets `PresentSettings::default()` with `formats.target` as its only format.
- `destroy` detaches the surface, then destroys the graph with its features, images and heaps, the GPU stores of meshes, materials and textures with their threads and backends, in that order, since each waits for the next, the atomic writes with what is still queued, the resource buffers, the bindless set, the frame ring, the direct storage, the device, the card and the RHI.
- The engine creates it when `EngineSettings::render_kind` is `Vulkan`, with `RenderSettings` made next to the RHI settings: `Fifo`, no HDR, scale 1, `draws` from the legacy `max_draw_calls` (100 000), `compute_group_size` from `RenderLimits` (256, as in legacy), the staging of direct storage from `RenderLimits::staging_size` (16 MB, its own, not the legacy `max_staging_size`), a CPU-to-GPU heap and a GPU-only heap of 4 MB each, the resource buffer limits from the legacy resource limits, the formats (`Bgra8UnormSrgb` for the target, `D32Float` for the depth) and, in the RHI settings, the bindless limits: 64 samplers, 4096 sampled and 512 storage images. It creates the mesh, material and texture `Store`s before the renderer and destroys them after: the material store holds `max_materials`, the texture store `max_texture_descriptors` (1024), since a texture's id is its place among the sampled images and the store takes the first places; the desktop app sets that from `AMBERLUME_RENDER=vulkan` and attaches a `Surface::Window` of its window. The engine draws a frame only while `is_attached()`, with the number it takes from its frame counter right before `render`.
