[← AmberLume](../README.md)

# resource_backends

The backends of resources and the parts they share. Right now: `MeshBackend`, which puts meshes into the GPU buffers, and `RangeAllocator`, which places data of any length in a piece of a buffer.

---

## Why

- **A backend reads its bytes in place.** `write` gets a mesh as it lies in the pack: the `MeshLayout` header, the table of submeshes, the streams in GPU layout. Every stream goes to `DirectStorage` as a slice of the pack, without a copy. Only what depends on where the data landed is built on the CPU: a `Submesh` for every entry of the table and the `Mesh` record.
- **The record goes last.** The streams and submeshes are sent together, so `DirectStorage` copies them in one batch, and only then waited for. The `Mesh` record at `id.index` is sent after the wait: within a batch the copies have no order, and a frame reads the table without waiting for `DirectStorage`, so a record sent with the data could land before it. `create` fills the whole table with `Mesh::EMPTY` before it returns; `erase` writes `Mesh::EMPTY` back, waits for it, and only then frees the ranges.
- **Buffers come in, allocators live inside.** The original buffers are in [`ResourceBuffers`](../resource_buffers/README.md), because terrain shares vertices and indices with models; the backend takes the holder whole and keeps duplicates of the buffers it needs. Its allocators are made from `ResourceBufferLimits`, the same numbers that size the buffers, and nobody else sees them. The table of meshes needs no allocator: a record sits at `id.index`.
- **For now a mesh is its geometry.** Every submesh takes material 0, the default; skins and bindings are not uploaded, and `Mesh` has no `binding_offset` until they are.
- **The allocator only counts.** It knows which ranges of its piece are taken, and nothing else: no buffer, no data, no ids. A backend keeps its buffers and writes into the ranges it got, so one allocator serves vertices, indices, bones or anything else.
- **A piece, not a whole buffer.** `create(base, capacity)` covers `[base, base + capacity)`. Buffers are shared, such as the vertices of models and of terrain, and each user gets its own piece; allocations never leave it.
- **First fit over a free list.** Free ranges are kept by offset. `allocate` takes the first one large enough and splits it; `release` merges the range back with its free neighbours, so freed space joins into one range again.
- **Shared between threads.** The threads of a GPU store write at once and the frame erases meanwhile, so the free list is under a lock and every method takes `&self`.

---

## How

```rust
let meshes = MeshBackend::create(direct_storage.duplicate("mesh backend"), &limits, &resource_buffers)?;
```

- `create(direct_storage, limits, resource_buffers)` fills the table and returns a backend for a [`GpuStore`](../gpu_stores/README.md#a-backend), which calls `write`, `erase` and `destroy`.

```rust
let bones = RangeAllocator::create(1000, 100);

let skeleton = bones.allocate(40)?;

assert_eq!(skeleton, Allocation { offset: 1000, size: 40 });

bones.release(skeleton);
```

- `allocate(size)` gives an `Allocation { offset, size }` in whatever units the backend counts: vertices, indices, bones. A size of zero fails with `RangeAllocatorError::ZeroSize`, a size no free range can hold with `RangeAllocatorError::OutOfSpace`: neither is a way to skip data, both are errors.
- `release(allocation)` takes back exactly what `allocate` gave.
