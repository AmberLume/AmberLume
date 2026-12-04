[← AmberLume](../README.md)

# stores

The engine side of resources: one store per resource family turns keys into ids and orders their loading. It knows neither the data, nor the GPU, nor frames.

---

## Why

- **Three layers, each knows its own.** The store knows keys and whether anyone uses a resource. A renderer's backend knows where the data lies on the GPU, the default record and the frames in flight; it loads with its own threads. The reader in `resources` turns a key into bytes. The store and the backend do not hold each other: the engine makes the channel of orders, the store sends into it, the backend receives; ids go back and forth as lists once a frame.
- **The id belongs to the store, not to the renderer.** `ResourceId` is an index into the backend's table plus a generation. The store owns the indices, so the ids in components outlive a renderer: a new backend loads the live entries again under the same ids.
- **A key is a `u64` hash.** Every resource loaded by key is found by that number alone, so there is no wrapper around it.
- **One original per key.** The store keeps `key → Original<Resource>`; components and orders hold duplicates. `load` never waits: it gives a duplicate at once, and a new key also gets an order.
- **Zero duplicates means unused, not free.** Frames in flight may still read the record, and how long to wait is the backend's knowledge, not the store's. So `get_unused` only takes the entry out and gives its id; the index stays taken until the backend gives the id back and `release` frees it with the next generation.
- **Only the order can mark a resource loaded.** Until then the backend's table points at the default record. A component reads `is_loaded`; the holder of the order, the backend, finishes it once the real record has replaced the default. An order cannot be built outside the crate.
- **Indices of one store are a piece of a table.** They run from `base` for `capacity` ids, so pieces of one table do not know each other, and a default slot below `base` stays free.

---

## How

```rust
let (sender, orders) = unbounded();
let meshes = Store::create(1, 4096, sender);

let ship = meshes.load(key)?;

let order = orders.recv()?;
order.finish();

assert!(ship.is_loaded());
```

- `Store::create(base, capacity, orders)` makes an empty store that sends its orders into `orders`; the receiving end goes to the backend.
- `load(key)` gives a `Duplicate<Resource>`: the same resource for a known key, a new index and a `StoreOrder` for a new one. With no free index it fails with `StoreError::OutOfIndices`. With no backend left to receive orders it panics: a store without a backend is a bug.
- `Resource` is `id` plus `is_loaded()`. A `StoreOrder` gives `key` and `id()`; `finish()` sets the flag and lets the order's duplicate go.

### Once a frame

```rust
let unused = meshes.get_unused();
```

- `get_unused()` takes out every entry that nobody holds, neither a component nor an order, and gives their ids to hand to the backend. The same key loaded later is a new entry with a new order.
- The backend erases those records and gives the ids back once the frames that saw them are done:

```rust
meshes.release(&released);
```

- `release(&ids)` frees their indices, each with the next generation.
- Call `get_unused` before the frame snapshot is built. Then the last frame that saw the ids is the previous one, and with `F` frames in flight they are free `F − 1` frames later: with 3, unused in frame 7, free at the start of frame 9. Called after the snapshot, the frame itself still sees them and one more frame is lost.

### Destroy

- `destroy()` unwraps every original; a resource still held panics with the list of its holders.
- Destroy the backend first: when it drops its receiving end, the orders it has not taken are dropped with their duplicates.
