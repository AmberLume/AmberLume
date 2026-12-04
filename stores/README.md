[← AmberLume](../README.md)

# stores

The engine side of resources: one store per resource family turns keys into ids and orders their loading. It knows neither the data, nor the GPU, nor frames.

---

## Why

- **One layer of a chain.** The store knows keys and whether anyone uses a resource. Its GPU store in the renderer takes the orders, reads the bytes with its own threads, gives them to its backend and waits out the frames in flight before erasing. The store and the GPU store do not hold each other: the engine makes the channel of orders, the store sends into it, the GPU store receives; ids go back and forth as lists once a frame. The whole chain, layer by layer: [`gpu_stores`](../gpu_stores/README.md#the-chain-layer-by-layer).
- **The id belongs to the store, not to the renderer.** `ResourceId` is an index into the backend's table plus a generation. The store owns the indices, so the ids in components outlive a renderer: a new GPU store loads the live entries again under the same ids.
- **A key is a `u64` hash.** Every resource loaded by key is found by that number alone, so there is no wrapper around it.
- **One original per key.** The store keeps `key → Original<Resource>`; components and orders hold duplicates. `load` never waits: it gives a duplicate at once, and a new key also gets an order.
- **Zero duplicates means unused, not free.** Frames in flight may still read the record, and how long to wait is the GPU store's knowledge, not the store's. So `get_unused` only takes the entry out and gives its id; the index stays taken until the GPU store gives the id back and `release` frees it with the next generation.
- **Only the order can mark a resource loaded or failed.** Until then the backend's table points at the default record. The holder of the order, the GPU store, finishes it once its backend has put the real record in place of the default. An order let go unfinished marks the resource failed: its write failed, or the GPU store was destroyed before taking it. So every order ends with an answer, and a thread blocked in `wait` never hangs. The state is set once. An order cannot be built outside the crate.
- **Indices of one store are a piece of a table.** They run from `base` for `capacity` ids, so pieces of one table do not know each other, and a default slot below `base` stays free.

---

## How

```rust
let (sender, orders) = unbounded();
let meshes = Store::create(1, 4096, sender);

let ship = meshes.load(key)?;

let order = orders.recv()?;
order.finish();

ship.wait()?;

assert!(ship.is_loaded());
```

- `Store::create(base, capacity, orders)` makes an empty store that sends its orders into `orders`; the receiving end goes to the GPU store.
- `load(key)` gives a `Duplicate<Resource>`: the same resource for a known key, a new index and a `StoreOrder` for a new one. With no free index it fails with `StoreError::OutOfIndices`. With no GPU store left to receive orders it panics: a store without its GPU store is a bug.
- `Resource` is `id`, `is_loaded()` and `wait()`. A `StoreOrder` gives `key` and `id()`; `finish()` marks the resource loaded and lets the order's duplicate go, and an order dropped unfinished marks it failed. `wait()` blocks until either: `Ok(())` for a loaded resource, `StoreError::LoadFailed` for a failed one.

### Once a frame

```rust
let unused = meshes.get_unused();
```

- `get_unused()` takes out every entry that nobody holds, neither a component nor an order, and gives their ids to hand to the GPU store. The same key loaded later is a new entry with a new order.
- The GPU store erases those records in its backend and gives the ids back once the frames that saw them are done:

```rust
meshes.release(&released);
```

- `release(&ids)` frees their indices, each with the next generation.
- Call `get_unused` before the frame snapshot is built. Then the last frame that saw the ids is the previous one, and with `F` frames in flight they are free `F − 1` frames later: with 3, unused in frame 7, free at the start of frame 9. Called after the snapshot, the frame itself still sees them and one more frame is lost.

### Destroy

- `destroy()` unwraps every original; a resource still held panics with the list of its holders.
- Destroy the GPU store first: when its threads drop the receiving ends, the orders they have not taken are dropped with their duplicates, and their resources are failed.
