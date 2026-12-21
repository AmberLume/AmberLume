[← AmberLume](../README.md)

# resource_backends

The backends of resources and the parts they share. Right now: `MeshBackend`, which puts meshes into the GPU buffers, `MaterialBackend`, which writes the table of materials, `TextureBackend`, which makes the images of textures, and `RangeAllocator`, which places data of any length in a piece of a buffer.

---

## Why

- **A backend reads its bytes in place.** `write` gets a mesh as it lies in the pack: the `MeshLayout` header, the table of submeshes, the streams in GPU layout. Every stream goes to `DirectStorage` as a part of its `Bytes` (`bytes.slice(offset..).slice(..size)`), without a copy. Only what depends on where the data landed is built on the CPU: a `Submesh` for every entry of the table and the `Mesh` record. They go as their bytes, copied once out of the typed records (`cast_slice(..).to_vec()`, `bytes_of(..).to_vec()`); `Mesh::EMPTY` is a constant and goes as its own bytes.
- **The record goes last, through the frame.** The streams and submeshes are sent together, so `DirectStorage` copies them in as few batches as its staging buffer allows, and only then waited for. The `Mesh` record at `id.index` goes to `AtomicWrites` after the wait: within a batch the copies have no order, so a record sent with the data could land before it, and `DirectStorage` knows no frames, so a frame could see the table change in the middle. The frame flushes the atomic writes before anything of it reads the table, so the record changes between two frames. `create` queues `Mesh::EMPTY` for the whole table the same way, before any record. `erase` queues `Mesh::EMPTY` and frees the ranges at once: the GPU store erases an id `F` frames after it fell out of use, so no frame in flight reads it, and the id goes back to the store only after `erase`, so a new record for it is queued after the `EMPTY`.
- **A failed write gives its ranges back.** `write` is `#[rollback]`: every range it allocates is registered with `rollback!`, so any `?` after it releases the ranges taken so far. The writes to `DirectStorage` cannot fail: they are all sent, then waited for, and a wait fails only when the device is lost, so no late copy lands in a range a neighbour has taken in the meantime. The placement goes into the map last, after the `Mesh` record: a range is either rolled back or kept by the placement, never both.
- **Buffers come in, allocators live inside.** The original buffers are in [`ResourceBuffers`](../resource_buffers/README.md), because terrain shares vertices and indices with models; the backend takes the holder whole and keeps duplicates of the buffers it needs. Its allocators are made from `ResourceBufferLimits`, the same numbers that size the buffers, and nobody else sees them. The table of meshes needs no allocator: a record sits at `id.index`.
- **A resource waits for what it names.** A submesh names its material, a material its three textures, by key. The backend loads them from their stores, which the engine made and the renderer gave it as duplicates, and keeps the returned resources for as long as it keeps its own: a texture is erased only once no material holds it, a material once no mesh does. The record that opens a resource goes out only after what it names is loaded: the `Mesh` record after the materials of its submeshes, a `Material` after its textures, so a frame never reads a material or a texture that is not there.
- **A place is an id.** `Submesh::material_index` is the id the material store gave, `Material`'s texture indices are the ids the texture store gave: the material sits at that index of the table, the texture at that place of the bindless set. Nothing translates them.
- **Textures are made where they load.** `TextureBackend` keeps a duplicate of the device and creates the image of a texture on the thread of its GPU store: the format and the size come from the `TextureLayout`, the usage is sampled and `upload`: direct storage writes it on its own queue, and the image is shared with the frames' queue from its creation. Every mip goes to `DirectStorage` as a part of its bytes; the writes cannot fail, so they are all sent first and waited for after. Then `bind_sampled` writes it at the place of its id. `erase` destroys it.
- **Images from memory are textures too.** The images of the UI come into the texture store with `insert`, in the same layout as a texture of a pack, written by the same `TextureLayout::pack`: the description and one mip behind it. Their formats are `R8_UNORM` for the glyph atlas and `RGBA8_SRGB` for color images, beside BC7 and ASTC of the packs, so `TextureBackend` loads them the same way and gives them a place among the textures.
- **For now a mesh has no skin.** Skins and bindings are not uploaded, and `Mesh` has no `binding_offset` until they are.
- **The allocator only counts.** It knows which ranges of its piece are taken, and nothing else: no buffer, no data, no ids. A backend keeps its buffers and writes into the ranges it got, so one allocator serves vertices, indices, bones or anything else.
- **A piece, not a whole buffer.** `create(base, capacity)` covers `[base, base + capacity)`. Buffers are shared, such as the vertices of models and of terrain, and each user gets its own piece; allocations never leave it.
- **First fit over a free list.** Free ranges are kept by offset. `allocate` takes the first one large enough and splits it; `release` merges the range back with its free neighbours, so freed space joins into one range again.
- **Shared between threads.** The threads of a GPU store write at once and the frame erases meanwhile, so the free list is under a lock and every method takes `&self`.

---

## How

```rust
let textures = TextureBackend::create(
    device.duplicate("texture backend"),
    direct_storage.duplicate("texture backend"),
    bindless.duplicate("texture backend"),
);

let materials = MaterialBackend::create(
    atomic_writes.duplicate("material backend"),
    &limits,
    texture_store.duplicate("material backend"),
    &resource_buffers,
);

let meshes = MeshBackend::create(
    direct_storage.duplicate("mesh backend"),
    atomic_writes.duplicate("mesh backend"),
    &limits,
    material_store.duplicate("mesh backend"),
    &resource_buffers,
);
```

- `MeshBackend::create(direct_storage, atomic_writes, limits, materials, resource_buffers)` queues the empty table of meshes, `MaterialBackend::create(atomic_writes, limits, textures, resource_buffers)` fills the table of materials with `Material::DEFAULT`, and `TextureBackend::create(device, direct_storage, bindless)` makes nothing yet. Each is a backend for a [`GpuStore`](../gpu_stores/README.md#a-backend), which calls `write`, `erase` and `destroy`.

```rust
let bones = RangeAllocator::create(1000, 100);

let skeleton = bones.allocate(40)?;

assert_eq!(skeleton, Allocation { offset: 1000, size: 40 });

bones.release(skeleton);
```

- `allocate(size)` gives an `Allocation { offset, size }` in whatever units the backend counts: vertices, indices, bones. A size of zero fails with `RangeAllocatorError::ZeroSize`, a size no free range can hold with `RangeAllocatorError::OutOfSpace`: neither is a way to skip data, both are errors.
- `release(allocation)` takes back exactly what `allocate` gave.

```rust
bones.write_metrics(&mut metric_scope);
```

- `write_metrics(metric_scope)` puts three counts into a scope of [`metric_store`](../metric_store/README.md), in the allocator's units: `capacity`, the size it was made with whatever its base; `used`, the sum of what is allocated; `largest free`, the biggest allocation that still fits, zero for a full allocator. `used` far below `capacity` with a small `largest free` means the free space is in pieces.
- `MeshBackend` opens a scope for each of its allocators in the scope its GPU store gives it: `submesh allocator`, `submesh bounds allocator`, `index allocator`, `vertex allocator`, `uv allocator`. `MaterialBackend` and `TextureBackend` have no allocators and write nothing.
