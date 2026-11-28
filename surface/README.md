[← AmberLume](../README.md)

# surface

Where the engine draws, described without any API: a window by its raw handles and size now, a headless surface by its parameters later. The engine and the renderers pass it through; each backend builds its own render surface and target from it.

---

## Why

- **The engine does not know where it draws.** It takes `&Surface` and hands it to the renderer as is. Whoever builds the surface decides whether it is a window or headless.
- **One description for every backend.** Only raw handles from `raw-window-handle` and plain sizes: Vulkan, DX12, Metal or WebGPU build their own surface from the same value.
- **Only the backend reads it.** A backend has to know every kind to build it, so the set is closed: `Surface` is an enum, and the backend matches it. The engine and the renderer never look inside.
- **The description is temporary.** It is read on `attach` and kept nowhere after that.

---

## How

```rust
let surface = Surface::Window { surface: WindowSurface { display, window, size } };

lume.attach_surface(&surface)?;
lume.resize_surface(size)?;
lume.detach_surface()?;
```

| Type | What it is |
|---|---|
| `Surface` | Where to draw: `Window { surface: WindowSurface }` |
| `WindowSurface` | A window: its raw handles and its size, an `Extent2D` from `math`. A backend's window branch takes exactly this type |

- The platform keeps the window alive while its surface is attached.
- A headless surface joins as another variant of `Surface`.
