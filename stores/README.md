[← AmberLume](../README.md)

# stores

The engine side of resources: one store per resource family turns keys into ids and orders their loading. It knows neither the data, nor the GPU, nor frames.

---

## Why

- **One layer of a chain.** The store knows keys and whether anyone uses a resource. Its GPU store in the renderer takes the orders, reads the bytes with its own threads, gives them to its backend and waits out the frames in flight before erasing. The store makes its own channel of orders and sends into it; the GPU store holds a duplicate of the store, its threads subscribe to the channel, and once a frame it takes the unused ids and gives the erased ones back itself. The whole chain, layer by layer: [`gpu_stores`](../gpu_stores/README.md#the-chain-layer-by-layer).
- **The id belongs to the store, not to the renderer.** `ResourceId` is an index into the backend's table plus a generation. The store owns the indices and is reached from the ECS, so components get ids without the renderer. It lives as long as its renderer: the engine creates it before the renderer and destroys it after, because the records behind the ids are on the renderer's device.
- **A key is a `u64` hash.** Every resource loaded by key is found by that number alone, so there is no wrapper around it.
- **One original per key.** The store keeps `key → Original<Resource>`; components and orders hold duplicates. `load` never waits: it gives a duplicate at once, and a new key also gets an order.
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
- `Resource` is `id`, `is_loaded()` and `wait()`. A `StoreOrder` gives `key` and `id()`; `finish()` marks the resource loaded and lets the order's duplicate go, and an order dropped unfinished marks it failed. `wait()` blocks until either: `Ok(())` for a loaded resource, `StoreError::LoadFailed` for a failed one.

### Once a frame

```rust
let unused = meshes.get_unused();
```

- `get_unused()` takes out every entry that nobody holds, neither a component nor an order, and gives their ids. The GPU store calls it in its `update`. The same key loaded later is a new entry with a new order.
- The GPU store erases those records in its backend and gives the ids back once the frames that saw them are done:

```rust
meshes.release(&released);
```

- `release(&ids)` frees their indices, each with the next generation.
- When both are called and how long the ids wait is the GPU store's: [`gpu_stores`](../gpu_stores/README.md#once-a-frame).

### Destroy

- `destroy()` drops the orders nobody took, with their duplicates, so their resources are failed, then unwraps every original; a resource still held panics with the list of its holders.
- Destroy the GPU store first: it holds a duplicate of the store, and its threads take orders until it is destroyed.
