[← AmberLume](../README.md)

# rollback

Undo of what a `create` made before it failed. A function marked `#[rollback]` lists its resources as `let name = rollback!(create, destroy);`, and an early exit destroys the ones made so far, the newest first.

---

## Why

- **One line per resource.** A resource and the way to destroy it stand together. The error paths are not written by hand, so the n-th resource does not repeat the destruction of the ones before it.
- **The value stays a value.** `name` is the created value itself, of its own type: no wrapper, no `commit`. Parts are destroyed by `destroy(self)` and never in `Drop`, so a guard object could not destroy a value the function holds. The macro writes the destruction into the function instead.
- **The stack is built when the function compiles.** The attribute walks the statements of the function from the top. After each `rollback!` it puts its destruction on the stack; into every `?` and `return Err(..)` below it writes the destructions on the stack, the newest first. A function that reaches its end destroys nothing.
- **Mistakes do not compile.** A value moved away before the last `?` would be destroyed twice, and the compiler reports the use of a moved value. Shadowing a name held by a rollback, a `rollback!` anywhere but a top-level `let` or the `map` of a collection, and a `?` hidden inside another macro are errors of the attribute.

---

## How

```rust
#[rollback]
pub fn create(device: &Original<R::Device>) -> Result<Self> {
    let layout = rollback!(Layout::create(device)?, layout.destroy());
    let pipeline = rollback!(Pipeline::create(device, &layout)?, pipeline.destroy());

    Ok(Self { layout, pipeline })
}
```

- `rollback!(create, destroy)`: `create` is any expression, usually ending in `?`; its own failure destroys only what came before it. `destroy` is an expression that uses the name.
- A collection is made item by item, each item with its own destruction: `let name: Vec<T> = iterator.map(|…| rollback!(create, |item| destroy)).collect();`. The attribute turns it into a loop. An item that fails destroys the items made before it, the newest first, and then everything above; after the loop the collection is one entry of the stack.

  ```rust
  let buffers: Vec<R::Buffer> = (0..frames_in_flight).map(|_| {
      rollback!(
          R::Buffer::create(device, description, label)?,
          |buffer| buffer.destroy(),
      )
  }).collect();
  ```

  The closure of `map` may have statements before `rollback!`, and its `?` exits the function, as in a loop. The item is named by the closure that destroys it. The type of the collection is written out: the attribute builds the collection before the first item.

- The error goes through `From`, as with `?`.
- A `?` inside a closure, an `async` block or a nested `fn` belongs to them and is left alone; the closure of `map` in a collection is the exception, since it becomes the body of a loop. An `Err(..)` as the last expression of the function is not an early exit; it is returned with `return`.
- Raw handles are copied, not moved, so the compiler does not see them destroyed twice. A Vulkan object is wrapped in a `*Handle` that is not `Copy`, as the shader modules, the pipeline layouts and the swapchain are: then a second destruction is a use of a moved value. A raw handle destroyed by hand in the middle of the function has no `?` after it.
- The temporaries of an expression with `?` live while its destructions run, so that expression does not hold a lock a destruction takes. The buffer and the image take memory from the allocator in a statement of their own.
- A value handed to a call that fails, such as the surface a target takes, is destroyed by that call; it is not registered after it is handed over.
