[← AmberLume](../README.md)

# static_size

A check, when the crate compiles, that a struct is exactly as large as it must be. `#[static_size(128)]` on a struct leaves the struct as it is and puts an assertion of its size next to it.

---

## Why

- **The size is said at the struct.** A block of push constants is exactly as large as the push constant range of the RHI's pipeline layout, 128 bytes. That size is a setting of the RHI, not a constant the compiler sees, so the struct states it itself, next to its `_pad0` tail.
- **A wrong size does not build.** The assertion is a `const`, so the struct's crate fails to compile, naming the struct and the size.
- **Any struct, any size.** The size is an expression, so a struct a shader reads can state its size the same way.

---

## How

```rust
#[repr(C)]
#[derive(Pod, Zeroable, Copy, Clone)]
#[static_size(128)]
pub(crate) struct MainPushConstants {
    pub view_projection: Mat4,

    pub entities: u64,
    pub draw_submeshes: u64,
    pub positions: u64,
    pub normal_tangents: u64,

    pub _pad0: [u32; 8],
}
```

- The attribute takes the size in bytes as an expression and puts `const _: () = assert!(size_of::<Name>() == size, "Name must be exactly <size> bytes");` after the struct.
- A wrong size stops the build at the attribute with `Name must be exactly 128 bytes`.
- Only a struct without generic parameters: the size of a generic struct depends on them. An attribute without a size is an error too.
