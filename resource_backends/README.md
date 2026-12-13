[← AmberLume](../README.md)

# resource_backends

The backends of resources and the parts they share. Right now: `MeshBackend`, which puts meshes into the GPU buffers, and `RangeAllocator`, which places data of any length in a piece of a buffer.

---

## Why

- **A backend reads its bytes in place.** `write` gets a mesh as it lies in the pack: the `MeshLayout` header, the table of submeshes, the streams in GPU layout. Every stream goes to `DirectStorage` as a slice of the pack's bytes, without a copy. Only what depends on where the data landed is built on the CPU: a `Submesh` for every entry of the table and the `Mesh` record. They go as their bytes, copied once out of the typed records (`cast_slice(..).to_vec()`, `bytes_of(..).to_vec()`); `Mesh::EMPTY` is a constant and goes as its own bytes.
- **The record goes last, through the frame.** The streams and submeshes are sent together, so `DirectStorage` copies them in as few batches as its staging buffer allows, and only then waited for. The `Mesh` record at `id.index` goes to `AtomicWrites` after the wait: within a batch the copies have no order, so a record sent with the data could land before it, and `DirectStorage` knows no frames, so a frame could see the table change in the middle. The frame flushes the atomic writes before anything of it reads the table, so the record changes between two frames. `create` queues `Mesh::EMPTY` for the whole table the same way, before any record. `erase` queues `Mesh::EMPTY` and frees the ranges at once: the GPU store erases an id `F` frames after it fell out of use, so no frame in flight reads it, and the id goes back to the store only after `erase`, so a new record for it is queued after the `EMPTY`.
- **Buffers come in, allocators live inside.** The original buffers are in [`ResourceBuffers`](../resource_buffers/README.md), because terrain shares vertices and indices with models; the backend takes the holder whole and keeps duplicates of the buffers it needs. Its allocators are made from `ResourceBufferLimits`, the same numbers that size the buffers, and nobody else sees them. The table of meshes needs no allocator: a record sits at `id.index`.
- **For now a mesh is its geometry.** Every submesh takes material 0, the default; skins and bindings are not uploaded, and `Mesh` has no `binding_offset` until they are.
- **The allocator only counts.** It knows which ranges of its piece are taken, and nothing else: no buffer, no data, no ids. A backend keeps its buffers and writes into the ranges it got, so one allocator serves vertices, indices, bones or anything else.
- **A piece, not a whole buffer.** `create(base, capacity)` covers `[base, base + capacity)`. Buffers are shared, such as the vertices of models and of terrain, and each user gets its own piece; allocations never leave it.
- **First fit over a free list.** Free ranges are kept by offset. `allocate` takes the first one large enough and splits it; `release` merges the range back with its free neighbours, so freed space joins into one range again.
- **Shared between threads.** The threads of a GPU store write at once and the frame erases meanwhile, so the free list is under a lock and every method takes `&self`.

---

## How

```rust
let meshes = MeshBackend::create(
    direct_storage.duplicate("mesh backend"),
    atomic_writes.duplicate("mesh backend"),
    &limits,
    &resource_buffers,
);
```

- `create(direct_storage, atomic_writes, limits, resource_buffers)` queues the empty table and returns a backend for a [`GpuStore`](../gpu_stores/README.md#a-backend), which calls `write`, `erase` and `destroy`.

```rust
let bones = RangeAllocator::create(1000, 100);

let skeleton = bones.allocate(40)?;

assert_eq!(skeleton, Allocation { offset: 1000, size: 40 });

bones.release(skeleton);
```

- `allocate(size)` gives an `Allocation { offset, size }` in whatever units the backend counts: vertices, indices, bones. A size of zero fails with `RangeAllocatorError::ZeroSize`, a size no free range can hold with `RangeAllocatorError::OutOfSpace`: neither is a way to skip data, both are errors.
- `release(allocation)` takes back exactly what `allocate` gave.
