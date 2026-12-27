[← AmberLume](../README.md)

# metric_store

A tree of named values collected while a piece of work runs: how long a step took, how many entities it drew, how many bytes it uploaded. Whoever does the work pushes the values, whoever shows them walks the tree. It knows neither the renderer nor frames.

---

## Why

- **A tree, because the work is nested.** A frame holds the render, the render its features, a feature its passes. A value belongs to the step that produced it, so it lies in that step's container, and the container lies in the container of the step that started it. A parent knows its children, not the other way round.
- **A node is a name and one value.** `MetricNode` is a container with children, a measured `TimeRange`, a count, a number, a boolean, a size in bytes or a timestamp: a time in milliseconds of the clock that wrote it, a moment or the span between two, as between two time marks of the GPU. Steps differ in what they have to tell: culling has what it culled and its cascades, an upload has its bytes. Each pushes only what it has, one node per value, so there is no common structure that every step has to fit.
- **A container is structure only.** It has a name and children and no time of its own. A time is a `Measurement` node, pushed by whoever measured. A container that only groups values measures nothing.
- **A name is a label, not a key.** Nothing is found by name. Nodes lie in the order they were pushed, two nodes of one container may share a name, and a reader shows them as they lie. Most names are `&'static str`; one that carries a number, such as a mip level, is a built `String`.
- **A store is made for one thing that is measured and names its root.** `MetricStore::create(name)` takes the name: the render, the world. `open_scope()` on the store gives the root scope, which carries that name, so nobody down the tree chooses it. The store starts empty: the root lies in it as a `Container` once the root scope is dropped. Opening the root scope again puts a second root with the same name next to the first.
- **The tree is built by scopes.** `open_scope()` on the store gives the root `MetricScope`, and `open_scope(name)` on a scope gives the next one. An open scope keeps its own name and its own children, and a mutable reference to the list it was opened from: the store's or its parent's children. Dropping it puts it there as a `Container` node. So the store keeps no stack: the nesting is the scopes themselves.
- **A scope is passed down, not the store.** The store stays with its owner and only gives the root scope and the snapshot: nothing is written into it directly. A step gets `&mut MetricScope`, pushes its values into it and opens scopes for the steps it starts.
- **Only the innermost scope can be written to.** While a scope is open, whatever it was opened from is mutably borrowed. A value cannot land in the wrong container and scopes cannot close out of order: the compiler checks both.
- **A scope lives in a local variable.** It closes when the block that opened it ends, and an early return with `?` ends the block too. It cannot be kept in a field and closed by another method. A time that starts in one method and ends in another is a `Stopwatch` kept as a plain value; its node is pushed where it stops.
- **Readers get a snapshot.** `take_snapshot()` takes the nodes out and leaves the store empty, so the store goes on collecting while the snapshot is read. It does not compile while a scope is open. When to take it is the owner's choice.
- **One writer.** Everything is written through `&mut`. Work on another thread collects into a store of its own.

---

## How

```rust
let mut store = MetricStore::create("render");

{
    let mut render = store.open_scope();

    {
        let mut culling = render.open_scope("culling");

        culling.push(MetricNode::Count {
            name: "culled".into(),
            value: 1240,
        });
    }

    render.push(MetricNode::Measurement {
        name: "execute".into(),
        range,
    });
}

let snapshot = store.take_snapshot();
```

The nodes in the snapshot:

```
render
  culling
    culled
  execute
```

- `MetricStore::create(name)` makes an empty store; `name` is the name of its root.
- `open_scope()` on the store gives the root `MetricScope`; `open_scope(name)` on a scope gives a scope inside it. A scope lies where it was opened as a container once dropped, and stays in the tree even when nothing was pushed into it.
- `push(node)` on a scope puts the node at the end of that scope.
- A name is anything that turns into `Cow<'static, str>`: `"culled"` or `format!("mip {index}")`. In a node it is written with `.into()`.
- `take_snapshot()` gives a `MetricSnapshot` and leaves the store empty.
- `snapshot.nodes` are the roots closed since the last snapshot, one for each time the root scope was opened, in that order. A reader walks them with one `match` over `MetricNode`.

### Nodes

| Node | Fields |
|---|---|
| `Container` | `name`, `children: Vec<MetricNode>` |
| `Measurement` | `name`, `range: TimeRange` from [`utils`](../utils/README.md#time) |
| `Count` | `name`, `value: u32` |
| `Number` | `name`, `value: f32` |
| `Boolean` | `name`, `value: bool` |
| `Bytes` | `name`, `value: u64` |
| `Timestamp` | `name`, `value: f64` |
