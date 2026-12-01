[← AmberLume](../README.md)

# render_graph

The frame as a sequence of features. The graph keeps the features in the order they were added and runs them one after another every frame. It is a wrapper: features are written in their own crates and added from outside.

---

## Why

- **A feature is a block of work, not a pass.** Environment, shadows, culling: each holds its own state and logic and decides every frame what to run. Some never draw.
- **No nodes and no list of them.** A step of a feature is its private method; `execute` calls the steps needed this frame. Nothing is sorted, so nothing is collected: the order of the frame is the order of the calls.
- **A feature is on when it is added.** The renderer builds the graph once with the features it needs; there is no `is_enabled`. A feature with nothing to do this frame (bloom at zero) calls nothing, and the graph is not rebuilt.
- **Images come by handle, as in the legacy graph.** The graph's image scope, reached with `image_scope()`, gives a `VirtualImage` for a placeholder and keeps the physical image under it. The owner of the image passes the handle to the features that use it and rebinds the physical image every frame; a feature gets it back with `get_physical_image`.
- **The graph does not know Vulkan.** It is generic over `R: Rhi` to hand the RHI's parts to the features; the backend is picked once, by the renderer, and every call is static.

---

## How

```rust
let mut graph = Graph::<VulkanRhi>::create();
let target_image = graph.image_scope().get_placeholder();
graph.add(EnvironmentFeature::create(target_image));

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
| `ImageResourceScope<R>` | The images by handle, as the legacy scope: `get_placeholder`, `rebind_image`, `get_physical_image` |
| `VirtualImage` | The handle of an image |

- `get_placeholder` gives the next free handle for an image whose physical image comes every frame, as the legacy graph does for the target. The renderer imports one now: its target. Creating images from a description comes with image allocation in the RHI.
- The legacy scope kept raw Vulkan handles; this one keeps a `Duplicate` of the image, whose `Original` stays with its owner. `rebind_image` puts the duplicate under its handle, and `get_physical_image` of a handle that has no image panics.
- An imported image is bound for one `execute`: at its end the scope releases the duplicates, so the owner can destroy or rebuild the image between frames (the swapchain does on resize).
- The context gives the RHI's parts as they are: a feature begins and ends its passes itself (`R::Pass::begin`, `pass.end`). Wrappers come when something has to happen around every pass.
- The context carries the snapshot itself; a feature reads the frame's data from it.
- `destroy` destroys the features in order; each feature logs it. A feature with GPU resources releases them there.
