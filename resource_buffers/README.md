[← AmberLume](../README.md)

# resource_buffers

`ResourceBuffers`: the GPU buffers that several users share, such as the vertices and indices of models and of terrain.

---

## Why

- **Originals here, duplicates at the users.** The holder keeps every buffer as an `Original`. A user takes the holder whole and keeps a `Duplicate` of each buffer it needs. `destroy` panics while a user still keeps one.
- **Below the renderer and the backends.** The renderer creates and owns the holder, because not every user of a buffer is a resource backend. A backend must see the type to take its buffers, and the renderer depends on the backends, so the type lives in its own crate. Terrain takes its buffers from here as well, without depending on the backends.
- **One set of numbers.** `ResourceBufferLimits` sizes the buffers, and a backend makes its allocators from the same object, so a buffer and the ranges inside it agree.
- **Split by data.** A buffer holds one kind of data: positions, indices, submeshes. Where each user writes is decided by its allocators, not here.

---

## How

```rust
let resource_buffers = ResourceBuffers::<R>::create(&device, &limits)?;

let meshes = MeshBackend::create(
    direct_storage.duplicate("mesh backend"),
    atomic_writes.duplicate("mesh backend"),
    &limits,
    materials.duplicate("mesh backend"),
    &resource_buffers,
);

meshes.destroy();
resource_buffers.destroy();
```

- `create(device, limits)` makes every buffer in GPU-only memory, for storage reads and copies in; `indices` also as an index buffer. If one fails, the ones already made are destroyed.
- Right now it holds the buffers of meshes: `meshes`, `submeshes`, `submesh_bounds`, `indices`, `positions`, `normal_tangents`, `uvs`, and the table of `materials`, sized by `ResourceBufferLimits::materials`.
