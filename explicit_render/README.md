[← AmberLume](../README.md)

# explicit_render

The explicit renderer: implements `render::Render` on top of [`explicit_rhi`](../explicit_rhi/README.md), once for every backend. Right now a frame only clears its image.

---

## Why

- **One renderer for every explicit API.** `ExplicitRender<Rhi: ExplicitRhi>` is written once; the engine picks the backend and keeps it as a `Box<dyn Render>`: `ExplicitRender::<VulkanRhi>`.
- **The card is picked once.** `create` takes a card from the RHI, a discrete one over the others, and makes the device and the frame ring on it. They live as long as the renderer.
- **Only the target lives with the surface.** `attach` builds the render surface, checks that the card can show frames on it and creates the target; `detach` destroys the target with its render surface. The renderer and its device survive a detach, so a surface can be attached again at runtime: the same window, another one, or a headless one later. Without a target the renderer draws nothing.
- **The renderer does not know what the surface is.** It hands the `Surface` to the backend as is and keeps it nowhere; a window or headless is decided by whoever builds it.
- **The clear color follows the snapshot's time.** It cycles every 6 seconds, so it is visible that frames keep coming while the window is resized.

---

## How

```rust
let mut render: Box<dyn Render> = Box::new(ExplicitRender::<VulkanRhi>::create(settings)?);
render.attach(&surface)?;
render.resize(size)?;
render.render(frame)?;
render.detach()?;
render.destroy()?;
```

- A frame takes the next frame slot, then the target's image; no image skips the frame. It begins the command buffer, moves the image to color attachment, clears it in a pass, moves it to present, submits and presents.
- `update_settings` does nothing yet: the target gets `PresentSettings::default()`.
- `destroy` detaches the surface, then destroys the frame ring, the device, the card and the RHI.
- The engine creates it when `EngineSettings::render_kind` is `Explicit`; the desktop app sets that from `AMBERLUME_RENDER=explicit` and attaches a `Surface::Window` of its window.
