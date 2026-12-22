[← AmberLume](../README.md)

# stores

The engine side of resources: one store per resource family turns keys, or bytes already in memory, into ids and orders their loading. It carries the bytes it is given without reading them, and knows neither the GPU nor frames.

---

## Why

- **One layer of a chain.** The store knows keys and whether anyone uses a resource. Its GPU store in the renderer takes the orders, reads the bytes with its own threads, gives them to its backend and waits out the frames in flight before erasing. The store makes its own channel of orders and sends into it; the GPU store holds a duplicate of the store, its threads subscribe to the channel, and once a frame it takes the unused ids and gives the erased ones back itself. The whole chain, layer by layer: [`gpu_stores`](../gpu_stores/README.md#the-chain-layer-by-layer).
- **The id belongs to the store, not to the renderer.** `ResourceId` is an index into the backend's table plus a generation. The store owns the indices and is reached from the ECS, so components get ids without the renderer. It lives as long as its renderer: the engine creates it before the renderer and destroys it after, because the records behind the ids are on the renderer's device.
- **A key is a `u64` hash.** A resource of a pack is named from data: a mesh names its material, a material its textures. Such a name has to be the same in every run, so it is the hash of the resource's path, made by the builder, and `load(key)` finds the resource by that number alone.
- **Bytes already in memory need no key.** Data that is not on disk, such as the images of the UI, comes as its bytes: `insert(bytes)` takes an index at once and orders the bytes as they are. Nothing in the data names such a resource, so the duplicate that `insert` gives is the only way to it, and every insert is a resource of its own. To change it, insert the new bytes and let the old duplicate go once the new resource is loaded: the frames in flight still read the old one, so nothing is written in its place. The store does not keep the bytes: the order carries them to the GPU store, and they go once written.
- **One original per resource, one map for all.** The store keeps `ResourceKey → Original<Resource>`: `Hash { hash }` for a resource loaded by key, `Index { index }` for an inserted one, which lies under the index the store gave it. A hash equal to some index is still another resource. Components and orders hold duplicates. `load` and `insert` never wait: they give a duplicate at once, and a new key or an insert also gets an order.
- **Zero duplicates means unused, not free.** Frames in flight may still read the record, and how long to wait is the GPU store's knowledge, not the store's. So `get_unused` only takes the entry out and gives its id; the index stays taken until the GPU store gives the id back and `release` frees it with the next generation.
- **Only the order can mark a resource loaded or failed.** Until then the backend's table points at the default record. The holder of the order, the GPU store, finishes it once its backend has put the real record in place of the default. An order let go unfinished marks the resource failed: its write failed, or the GPU store was destroyed before taking it. So every order ends with an answer, and a thread blocked in `wait` never hangs. The state is set once. An order cannot be built outside the crate.
- **Indices of one store are a piece of a table.** They run from `base` for `capacity` ids, so pieces of one table do not know each other, and a default slot below `base` stays free.

---

## How

```rust
let meshes = Store::create(1, 4096);
let orders = meshes.subscribe();

let ship = meshes.load(key)?;

let order = orders.recv()?;
order.finish();

ship.wait()?;

assert!(ship.is_loaded());
```

- `Store::create(base, capacity)` makes an empty store with its own channel of orders. It keeps a receiving end itself, so the channel is open as long as the store and sending never fails.
- `subscribe()` gives a receiving end of the orders: the GPU store's threads take them from it.
- `load(key)` gives a `Duplicate<Resource>`: the same resource for a known key, a new index and a `StoreOrder` for a new one. With no free index it fails with `StoreError::OutOfIndices`.
- `insert(bytes)` takes `Bytes` from the `bytes` crate and gives a `Duplicate<Resource>` of a new resource with a new index and a `StoreOrder` that carries the bytes. With no free index it fails with `StoreError::OutOfIndices`.
- `Resource` is `id`, `is_loaded()` and `wait()`. A `StoreOrder` gives `input` and `id()`; `input` is a `StoreInput`: `Key { key }` from `load` or `Bytes { bytes }` from `insert`. `finish()` marks the resource loaded and lets the order's duplicate go, and an order dropped unfinished marks it failed. `wait()` blocks until either: `Ok(())` for a loaded resource, `StoreError::LoadFailed` for a failed one.

### Once a frame

```rust
let unused = meshes.get_unused();
```

- `get_unused()` takes out every entry that nobody holds, neither a component nor an order, loaded by key or inserted, and gives their ids. The GPU store calls it in its `update`. The same key loaded later is a new entry with a new order.
- The GPU store erases those records in its backend and gives the ids back once the frames that saw them are done:

```rust
meshes.release(&released);
```

- `release(&ids)` frees their indices, each with the next generation.
- When both are called and how long the ids wait is the GPU store's: [`gpu_stores`](../gpu_stores/README.md#once-a-frame).

### Metrics

```rust
meshes.write_metrics(&mut metric_scope);
```

- `write_metrics(metric_scope)` puts two counts into a scope of [`metric_store`](../metric_store/README.md). The store writes them itself and gives no numbers out; it does not name the scope either: whoever holds the store opens one for it.
- `capacity` is the number of indices of the store, whatever its `base`.
- `used` is how many of them are taken. `load` of a new key and `insert` take an index, and it stays taken until `release`: a resource that `get_unused` took out still counts while the GPU store waits out the frames in flight.

### Destroy

- `destroy()` drops the orders nobody took, with their duplicates, so their resources are failed, then unwraps every original; a resource still held panics with the list of its holders.
- Destroy the GPU store first: it holds a duplicate of the store, and its threads take orders until it is destroyed.
