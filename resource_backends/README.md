[← AmberLume](../README.md)

# resource_backends

The backends of resources and the parts they share. Right now: `RangeAllocator`, which places data of any length in a piece of a buffer.

---

## Why

- **The allocator only counts.** It knows which ranges of its piece are taken, and nothing else: no buffer, no data, no ids. A backend keeps its buffers and writes into the ranges it got, so one allocator serves vertices, indices, bones or anything else.
- **A piece, not a whole buffer.** `create(base, capacity)` covers `[base, base + capacity)`. Buffers are shared, such as the vertices of models and of terrain, and each user gets its own piece; allocations never leave it.
- **First fit over a free list.** Free ranges are kept by offset. `allocate` takes the first one large enough and splits it; `release` merges the range back with its free neighbours, so freed space joins into one range again.
- **Shared between threads.** The threads of a GPU store write at once and the frame erases meanwhile, so the free list is under a lock and every method takes `&self`.

---

## How

```rust
let bones = RangeAllocator::create(1000, 100);

let skeleton = bones.allocate(40)?;

assert_eq!(skeleton, Allocation { offset: 1000, size: 40 });

bones.release(skeleton);
```

- `allocate(size)` gives an `Allocation { offset, size }` in whatever units the backend counts: vertices, indices, bones. A size of zero fails with `RangeAllocatorError::ZeroSize`, a size no free range can hold with `RangeAllocatorError::OutOfSpace`: neither is a way to skip data, both are errors.
- `release(allocation)` takes back exactly what `allocate` gave.
