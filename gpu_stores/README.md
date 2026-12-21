[← AmberLume](../README.md)

# gpu_stores

The GPU side of resources, the pair of [`stores`](../stores/README.md): a `GpuStore` takes the orders of its store, reads their bytes by key or takes the bytes they carry, gives them to its backend, and erases what nobody uses once the frames in flight are done with it.

---

## The chain, layer by layer

A resource passes through six layers. Each knows only its own part; between them go values: orders through the store's channel, ids as lists once a frame.

1. **Component: the user of a resource.** It holds a `Duplicate<Resource>` from the store, puts its `id` into the frame snapshot and may read `is_loaded()` or block on `wait()`. Letting the duplicate go is the only way to say the resource is no longer needed.

   *Why:* there is no unload call to forget or to make twice; a resource lives exactly as long as someone holds it.

2. **`Store`: the engine side, [`stores`](../stores/README.md).** One per resource family. `load(key)` gives a duplicate at once; for a new key it also takes an id from its piece of indices, keeps the original by key and sends an order. `insert(bytes)` does the same for bytes already in memory, without a key. Once a frame `get_unused()` takes out what nobody holds, and `release(&ids)` frees indices with the next generation.

   *Why:* ids live in components, so the engine owns them and the ECS reaches the store. It lives as long as the renderer, because the records behind the ids are on its device. The store knows who uses what, but not the GPU or frames; inserted bytes pass through it unread.

3. **Orders: the store's own channel.** The store sends a `StoreOrder` into it: the input, a key or bytes, the id and a duplicate. The threads of the GPU store subscribe with `store.subscribe()` and receive.

   *Why:* the store only knows that someone takes its orders. It keeps a receiving end itself, so sending never fails, and the orders nobody took are dropped in its `destroy`. The duplicate in the order keeps a loading resource from looking unused. Only the order can mark the resource loaded, and only `stores` can build one.

4. **`GpuStore`: the renderer side, this crate.** One per store, the same code for every kind of resource. It holds a duplicate of its store. Its threads take the orders, read the bytes of a key or take the bytes of an insert, give them to the backend and finish the orders. Once a frame `update(frame_number)` erases what the store gave as unused, after the frames in flight are done with it, gives the ids back and takes the newly unused ones.

   *Why:* threads, reading, orders and frames in flight are the same for meshes, skeletons and textures, so they are written once, and a new kind of resource only adds a backend. It lives in the renderer because the frames in flight and the GPU are the renderer's.

5. **Reader: `ResourceReader` in `resources`.** `get_resource(key)` gives the bytes of a resource from the packs the platform opened. The bytes are `&'static`: a pack stays mapped for the whole run, so the GPU store wraps them into `Bytes` and a backend hands a part of them to `DirectStorage` without a copy. A key is a `ResourceKey`: the builder makes it from the resource's path, the first 8 bytes of the path's BLAKE3, little-endian. The store keeps it as a plain `u64`, and the GPU store wraps it back into a `ResourceKey` for the reader. A key the reader does not know is a bug and panics.

   *Why:* nothing above the platform touches files. The hash is the same in every run and on every machine, so a key is stored and compared as a plain `u64`.

6. **`ResourceBackend`: one per kind of resource.** `write(id, bytes)` parses the bytes, places them in its pools, uploads them and puts the real record at the id in place of the default. `erase(id)` frees what `write` placed and puts the default back. `destroy` frees everything. The backend keeps its placements by id. The bytes are `Bytes` from the `bytes` crate, and the backend does not know where they came from: the GPU store wraps the bytes of a pack with `Bytes::from_static`, and an insert carries `Bytes` already. `slice` gives a part of them that `DirectStorage` can keep until its copy is done.

   *Why:* everything about one kind of resource is in one place, and nothing else is there: no disk, no threads, no orders, no frames. Bytes from a pack go on without a copy, bytes from memory without one either: every part points into the same memory, and the bytes of an insert go away with the last part.

### Loading

1. A component calls `store.load(key)`, or `store.insert(bytes)`, and holds the duplicate; its id points at the default record.
2. For a new key or an insert, the store takes an id and sends an order.
3. A thread of the GPU store takes the order and reads the bytes by key, or takes the bytes the order carries.
4. The backend writes them: placement, upload, the real record in place of the default.
5. The thread calls `order.finish()`: the resource is loaded, `is_loaded()` turns true, `wait()` returns `Ok`, and the order's duplicate goes.

If the read or the write fails, the error goes to the log and the order is let go unfinished: the resource is failed, `is_loaded()` stays false, `wait()` returns `StoreError::LoadFailed`, and the record stays the default. Once nobody holds the resource, it is erased like any other.

### Once a frame

1. The renderer takes the slot of the frame's number, `frame_number % F`, from the frame ring: the ring waits until the GPU is done with that slot.
2. `gpu_store.update(frame_number)` takes the list of the same slot, filled `F` frames back. It erases those ids in the backend and gives them back with `store.release(&ids)`: their indices are freed with the next generation; a later `load` may get such an index again.
3. Then it fills the slot's list with `store.get_unused()`: what nobody holds, neither a component nor an order.

An id taken as unused in frame `N` may still be seen by frame `N`: its snapshot was built before. Frame `N` is done once frame `N + F` has its slot: with 3, unused in frame 7, erased in frame 10. The frame number comes with the frame and never skips, so every frame in between has waited for its own slot, and the frames before `N` are done too. An index comes back only after the erase, so a new resource never takes a slot that a frame still reads for the old one.

### Destroy

1. `gpu_store.destroy()` closes its stop channel; the threads leave and are joined, then the backend is destroyed and the duplicate of the store goes. The ids still waiting to be erased go with the backend.
2. Once the components have let their duplicates go, `store.destroy()` drops the orders nobody took, with their duplicates, so their resources are failed, and unwraps every original; a resource still held panics with its holders.

The GPU store goes first: it holds a duplicate of the store, and the store's original is unwrapped only once every duplicate is gone.

---

## Why

- **One GPU store per store, each with its own threads.** A model's thread waits for its skeleton synchronously, with `wait()`. With one pool for everything, waiting models could take all the threads and leave none to load the skeleton.
- **A fixed pool, not a thread per order.** A level start orders hundreds of resources at once; the threads are made once in `create` and all wait on the same channel, which hands each order to one of them.
- **Its own stop channel.** A thread sleeps in the channel of orders until an order comes; the channel never closes while the store lives, because the store keeps a receiving end, and the store outlives the GPU store. So `destroy` drops a channel of its own, and every thread wakes up and leaves.

---

## How

```rust
let meshes = Original::create(Store::create(Mesh::DEFAULT_INDEX + 1, limits.meshes - 1));

let gpu_meshes = GpuStore::create(frames_in_flight, 2, reader.clone(), meshes.duplicate("renderer"), mesh_backend);
```

- `GpuStore::create(frames_in_flight, threads, reader, store, backend)` keeps the duplicate of the store and the backend, and starts `threads` threads, each subscribed to the store's orders.
- A panic in a thread, from the reader or the backend, comes out in `destroy`, which panics on joining it.

### A backend

```rust
impl ResourceBackend for MeshBackend {
    fn write(&self, id: ResourceId, bytes: Bytes) -> Result<()> { ... }

    fn erase(&self, id: ResourceId) { ... }

    fn write_metrics(&self, metric_scope: &mut MetricScope<'_>) { ... }

    fn destroy(self) { ... }
}
```

- `write` returns an error when it cannot take the bytes; the GPU store logs it and the default stays.
- Several threads call `write` at once, and `erase` comes from the frame's thread meanwhile, so a backend is `Send + Sync`.

### Once a frame

```rust
let frame = frame_ring.acquire(snapshot.frame_number)?;

gpu_meshes.update(snapshot.frame_number);
```

- `update` comes once a frame, after the frame ring has given the slot of the same number. The numbers go one by one and never skip.

### Metrics

```rust
gpu_meshes.write_metrics(&mut metric_scope);
```

- `write_metrics(metric_scope)` hands the scope of [`metric_store`](../metric_store/README.md) to its store, which writes `capacity` and `used` of its indices, and then to the backend, which writes what it keeps: the mesh backend its allocators, a backend with nothing to tell writes nothing. So one container holds everything about one kind of resource, and nobody reads the numbers out of the store or the backend.
- The GPU store does not name the scope: the renderer opens one per store.

### Destroy

```rust
gpu_meshes.destroy();
meshes.unwrap().destroy();
```
