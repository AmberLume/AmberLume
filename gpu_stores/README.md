[← AmberLume](../README.md)

# gpu_stores

The GPU side of resources, the pair of [`stores`](../stores/README.md): a `GpuStore` takes the orders of its store, reads their bytes by key and gives them to its backend, and erases what nobody uses once the frames in flight are done with it.

---

## The chain, layer by layer

A resource passes through six layers. Each knows only its own part; between them go values: orders through a channel, ids as lists once a frame.

1. **Component: the user of a resource.** It holds a `Duplicate<Resource>` from the store, puts its `id` into the frame snapshot and may read `is_loaded()` or block on `wait()`. Letting the duplicate go is the only way to say the resource is no longer needed.

   *Why:* there is no unload call to forget or to make twice; a resource lives exactly as long as someone holds it.

2. **`Store`: the engine side, [`stores`](../stores/README.md).** One per resource family. `load(key)` gives a duplicate at once; for a new key it also takes an id from its piece of indices, keeps the original by key and sends an order. Once a frame `get_unused()` takes out what nobody holds, and `release(&ids)` frees indices with the next generation.

   *Why:* ids live in components and must outlive a renderer, so the engine owns them. The store knows who uses what, but not the data, the GPU or frames, so it works without a renderer.

3. **Orders: a channel the engine makes.** The store sends a `StoreOrder` into it: the key, the id and a duplicate. The threads of the GPU store receive.

   *Why:* the store and the GPU store do not hold each other; the store only knows that someone takes its orders. The duplicate in the order keeps a loading resource from looking unused. Only the order can mark the resource loaded, and only `stores` can build one.

4. **`GpuStore`: the renderer side, this crate.** One per store, the same code for every kind of resource. Its threads take the orders, read the bytes, give them to the backend and finish the orders. Once a frame it erases what the store gave as unused, after the frames in flight are done with it, and gives the ids back.

   *Why:* threads, reading, orders and frames in flight are the same for meshes, skeletons and textures, so they are written once, and a new kind of resource only adds a backend. It lives in the renderer because the frames in flight and the GPU are the renderer's.

5. **Reader: `ResourceReader` in `resources`.** `get_resource(key)` gives the bytes of a resource from the packs the platform opened. The bytes are `&'static`: a pack stays mapped for the whole run, so a backend hands a slice of it to `DirectStorage` without a copy. A key is a `ResourceKey`: the builder makes it from the resource's path, the first 8 bytes of the path's BLAKE3, little-endian. The store keeps it as a plain `u64`, and the GPU store wraps it back into a `ResourceKey` for the reader. A key the reader does not know is a bug and panics.

   *Why:* nothing above the platform touches files. The hash is the same in every run and on every machine, so a key is stored and compared as a plain `u64`.

6. **`ResourceBackend`: one per kind of resource.** `write(id, bytes)` parses the bytes, places them in its pools, uploads them and puts the real record at the id in place of the default. `erase(id)` frees what `write` placed and puts the default back. `destroy` frees everything. The backend keeps its placements by id.

   *Why:* everything about one kind of resource is in one place, and nothing else is there: no disk, no threads, no orders, no frames.

### Loading

1. A component calls `store.load(key)` and holds the duplicate; its id points at the default record.
2. For a new key, the store takes an id and sends an order.
3. A thread of the GPU store takes the order and reads the bytes by key.
4. The backend writes them: placement, upload, the real record in place of the default.
5. The thread calls `order.finish()`: the resource is loaded, `is_loaded()` turns true, `wait()` returns `Ok`, and the order's duplicate goes.

If the read or the write fails, the error goes to the log and the order is let go unfinished: the resource is failed, `is_loaded()` stays false, `wait()` returns `StoreError::LoadFailed`, and the record stays the default. Once nobody holds the resource, it is erased like any other.

### Once a frame

1. Before the frame snapshot is built, `store.get_unused()` takes out what nobody holds, neither a component nor an order.
2. `gpu_store.erase(frame, &unused)` remembers those ids with the frame.
3. After the frame's fence wait, `gpu_store.get_erased(frame)` erases in the backend the ids whose frames are done and gives them back.
4. `store.release(&erased)` frees their indices with the next generation; a later `load` may get such an index again.

With `F` frames in flight, an id unused in frame `N` was last seen by frame `N − 1`, which is done at the start of frame `N + F − 1`: with 3, unused in frame 7, erased in frame 9. An index comes back only after the erase, so a new resource never takes a slot that a frame still reads for the old one.

### Destroy

1. `gpu_store.destroy()` closes its stop channel; the threads leave and are joined, then the backend is destroyed. The orders nobody took are dropped with their duplicates, and their resources are failed; the ids still waiting to be erased go with the backend.
2. Once the components have let their duplicates go, `store.destroy()` unwraps every original; a resource still held panics with its holders.

The GPU store goes first: the store's sender keeps the channel of orders open, and the store can be destroyed only once the orders, with their duplicates, are gone.

---

## Why

- **One GPU store per store, each with its own threads.** A model's thread waits for its skeleton synchronously, with `wait()`. With one pool for everything, waiting models could take all the threads and leave none to load the skeleton.
- **A fixed pool, not a thread per order.** A level start orders hundreds of resources at once; the threads are made once in `create` and all wait on the same channel, which hands each order to one of them.
- **Its own stop channel.** A thread sleeps in the channel of orders until an order comes or the channel closes, and it closes only with the store, which outlives the GPU store. So `destroy` drops a channel of its own, and every thread wakes up and leaves.

---

## How

```rust
let (sender, orders) = unbounded();
let meshes = Store::create(1, 4096, sender);

let gpu_meshes = GpuStore::create(frames_in_flight, 4, reader.clone(), orders, mesh_backend);
```

- `GpuStore::create(frames_in_flight, threads, reader, orders, backend)` starts `threads` threads on the receiving end of the store's orders and keeps the backend.
- A panic in a thread, from the reader or the backend, comes out in `destroy`, which panics on joining it.

### A backend

```rust
impl ResourceBackend for MeshBackend {
    fn write(&self, id: ResourceId, bytes: &'static [u8]) -> Result<()> { ... }

    fn erase(&self, id: ResourceId) { ... }

    fn destroy(self) { ... }
}
```

- `write` returns an error when it cannot take the bytes; the GPU store logs it and the default stays.
- Several threads call `write` at once, and `erase` comes from the frame's thread meanwhile, so a backend is `Send + Sync`.

### Once a frame

```rust
let unused = meshes.get_unused();

gpu_meshes.erase(frame, &unused);

let erased = gpu_meshes.get_erased(frame);

meshes.release(&erased);
```

- The frames given to `erase` and `get_erased` never go back.

### Destroy

```rust
gpu_meshes.destroy();
meshes.destroy();
```
