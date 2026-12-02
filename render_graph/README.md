[← AmberLume](../README.md)

# render_graph

The frame as a sequence of features. The graph keeps the features in the order they were added and runs them one after another every frame. It is a wrapper: features are written in their own crates and added from outside.

---

## Why

- **A feature is a block of work, not a pass.** Environment, shadows, culling: each holds its own state and logic and decides every frame what to run. Some never draw.
- **No nodes and no list of them.** A step of a feature is its private method; `execute` calls the steps needed this frame. Nothing is sorted, so nothing is collected: the order of the frame is the order of the calls.
- **A feature is on when it is added.** The renderer builds the graph once with the features it needs; there is no `is_enabled`. A feature with nothing to do this frame (bloom at zero) calls nothing, and the graph is not rebuilt.
- **Images come by handle, as in the legacy graph.** The graph's image scope, reached with `image_scope()`, gives a `VirtualImage` for a placeholder or for an image it creates from a description, and keeps the physical image under it. Whoever got the handle passes it to the features that use it; an imported image is rebound every frame. A feature gets the physical image with `get_physical_image`.
- **The graph does not know Vulkan.** It is generic over `R: Rhi` to hand the RHI's parts to the features; the backend is picked once, by the renderer, and every call is static.

---

## How

```rust
let mut graph = Graph::<VulkanRhi>::create();
let target_image = graph.image_scope().get_placeholder();
let main_image = graph.image_scope().create_from_description("main", blueprint);
graph.add(EnvironmentFeature::create(target_image));

graph.image_scope().set_target_size(&device, image.image().size())?;
graph.image_scope().rebind_image(target_image, image.image().duplicate("image scope"));
graph.execute(command_buffer, &snapshot)?;

graph.destroy();
```

Inside a feature:

```rust
let image = context.image.get_physical_image(self.target);
```

| Type | What it is |
|---|---|
| `Graph<R>` | The features in the order they were added and the image scope |
| `Feature<R>` | `execute(&mut self, context)` every frame, `destroy(self: Box<Self>)` once |
| `Context<'frame, R>` | One frame, made by `execute`: the command buffer, the image scope, the frame snapshot |
| `ImageResourceScope<R>` | The images by handle, as the legacy scope: `get_placeholder`, `create_from_description`, `rebind_image`, `set_target_size`, `get_physical_image` |
| `ImageBlueprint` | An image the scope creates: its size, format, usage, mip levels and layers |
| `ImageSize` | `Target { pow }`: the target's size shifted right by `pow` (half, quarter); `Absolute { extent }`: a fixed size (shadow cascades) |
| `VirtualImage` | The handle of an image |

- `get_placeholder` gives the next free handle for an image whose physical image comes every frame, as the legacy graph does for the target. The renderer imports one now: its target.
- `create_from_description` gives a handle for an image the scope creates itself, as legacy `create_image`, and keeps its label and blueprint apart from the physical images. The physical images, created (`Transient`) and imported (`Imported`), live in one map; the kind follows the method. An image not made yet is simply not in it.
- The scope creates its images in `set_target_size`, which the renderer calls every frame with the device and the target's size. It goes over the descriptions: an image that is missing, or whose size is not its blueprint's size for this target, is made again. No last size is kept: the image's own size is compared, so an absolute image is made once and a failed one is tried again the next frame. The old image is destroyed at once: the size changes only after a swapchain rebuild, which has waited for the queue to be idle.
- Creating an image takes the device's `Original`, as every part's `create` does, so the scope gets it in `set_target_size` and keeps no duplicate of it.
- A pool by label, to keep the images across a rebuild of the graph, comes with the rebuild.
- The legacy scope kept raw Vulkan handles; this one keeps a `Duplicate` of the image, whose `Original` stays with its owner. `rebind_image` puts the duplicate under its handle, and `get_physical_image` of a handle that has no image panics.
- An imported image is bound for one `execute`: at its end the scope releases the duplicates, so the owner can destroy or rebuild the image between frames (the swapchain does on resize). Created images stay.
- The context gives the RHI's parts as they are: a feature begins and ends its passes itself (`R::Pass::begin`, `pass.end`). Wrappers come when something has to happen around every pass.
- The context carries the snapshot itself; a feature reads the frame's data from it.
- `destroy` destroys the features in order; each feature logs it. A feature with GPU resources releases them there. Then the scope destroys the images it created.
