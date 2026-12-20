[← AmberLume](../README.md)

# utils

Small types and functions shared by the whole project.

---

## Why

- **One original, labelled duplicates.** `Original<T>` is the only owner of a value. Everyone else who keeps the value holds a `Duplicate<T>` taken from it: a part made from another keeps a duplicate of it. A duplicate records its label and the file and line where it was taken, so a value that is still held when it should be destroyed is found by name, not by a bare count.
- **A duplicate is for keeping, not for passing.** Within a call the value goes as `&T`. A raw handle or pointer is a copy the original does not see, so whoever keeps one keeps a duplicate of its owner instead; an index into the owner's data is safe.
- **The original does not destroy.** It only gives the value back. The value is torn down by its own `destroy`, at the moment its owner chooses: at zero duplicates, once a frame, by an LRU, or at shutdown. Nothing is torn down in `Drop`.
- **A lost duplicate is a bug, so it panics.** Unwrapping an original that still has duplicates, or dropping an original without unwrapping it, panics with the list of duplicates. An early return with `?` past a live original is such a drop.
- **C APIs take strings as pointers.** Vulkan takes extension and layer names as an array of `*const c_char`. `c_string_pointers` builds that array from `&CStr`, so the cast is not repeated at every call.
- **Time is measured from a start to an end, not with a bare clock.** Whoever measures starts a `Stopwatch` and stops it; what comes out is a `TimeRange`, both ends of the measured time. The clock is read in one place, and a measurement that has started but not ended is not a `TimeRange` yet.

---

## How

### Original and duplicates

```rust
let image = Original::create(image);
let albedo = image.duplicate("material albedo");

drop(albedo);
image.unwrap().destroy(&device);
```

- `Original::create(value)` takes the value; the original always has it.
- `duplicate(label)` gives a `Duplicate<T>`, on the original and on a duplicate alike.
- `duplicate_count()` is the number of live duplicates. Dropping a duplicate removes it.
- `unwrap()` gives the value back when no duplicate is alive. Otherwise it panics:

```
Unwrap of a duplicated original: Original<vulkan_rhi::device::vulkan_device::VulkanDevice> has 2 duplicates
  frame at vulkan_rhi/src/frame/vulkan_frame.rs:24:28
  command buffer at vulkan_rhi/src/command/vulkan_command_buffer.rs:46:28
```

- Dropping an original without `unwrap` panics the same way, unless the thread is already panicking.
- The original and a duplicate both give `&T`.

### C strings

```rust
let extensions = c_string_pointers(VulkanPhysicalDevice::EXTENSIONS);
let layers = c_string_pointers(validation_layer.iter().map(|_| ValidationLayer::NAME));
```

- `c_string_pointers` takes any iterator of `&CStr` and gives a `Vec<*const c_char>` in the same order.
- The pointers do not keep the strings alive: pass `&'static CStr` constants, or keep the strings until the call that reads the array returns.

### Time

```rust
let stopwatch = Stopwatch::start();

record(command_buffer);

let execute = stopwatch.stop();
let duration = execute.duration();
```

- `Stopwatch::start()` makes a stopwatch and takes its start at once.
- `stop()` takes the stopwatch and gives a `TimeRange { start, end }`: a stopwatch is stopped once.
- `TimeRange::duration()` is the time between its ends. A `TimeRange` is `Copy`.
- The clock is read only here. A platform whose clock is another one replaces it in this module, and whoever measures does not change.
