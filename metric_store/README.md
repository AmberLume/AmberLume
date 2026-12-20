[← AmberLume](../README.md)

# metric_store

A tree of named values collected while a piece of work runs: how long a step took, how many entities it drew, how many bytes it uploaded. Whoever does the work pushes the values, whoever shows them walks the tree. It knows neither the renderer nor frames.

---

## Why

- **A tree, because the work is nested.** A frame holds the render, the render its features, a feature its passes. A value belongs to the step that produced it, so it lies in that step's container, and the container lies in the container of the step that started it. A parent knows its children, not the other way round.
- **A node is a name and one value.** `MetricNode` is a container with children, a measured `TimeRange`, a count, a number, a boolean or a size in bytes. Steps differ in what they have to tell: culling has what it culled and its cascades, an upload has its bytes. Each pushes only what it has, one node per value, so there is no common structure that every step has to fit.
- **A container is structure only.** It has a name and children and no time of its own. A time is a `Measurement` node, pushed by whoever measured. A container that only groups values measures nothing.
- **A name is a label, not a key.** Nothing is found by name. Nodes lie in the order they were pushed, two nodes of one container may share a name, and a reader shows them as they lie. Most names are `&'static str`; one that carries a number, such as a mip level, is a built `String`.
- **The store starts empty and has no root node.** It keeps a plain list of nodes. Opening a scope from the store is what puts a node there, so the render, the world and whatever else is measured lie side by side on the top level.
- **The tree is built by scopes.** `open_scope(name)` on the store gives a `MetricScope`, and a scope opens the next one the same way. An open scope keeps its own name and its own children, and a mutable reference to the list it was opened from: the store's or its parent's children. Dropping it puts it there as a `Container` node. So the store keeps no stack: the nesting is the scopes themselves.
- **A scope is passed down, not the store.** The store stays with its owner. A step gets `&mut MetricScope`, pushes its values into it and opens scopes for the steps it starts.
- **Only the innermost scope can be written to.** While a scope is open, whatever it was opened from is mutably borrowed. A value cannot land in the wrong container and scopes cannot close out of order: the compiler checks both.
- **A scope lives in a local variable.** It closes when the block that opened it ends, and an early return with `?` ends the block too. It cannot be kept in a field and closed by another method. A time that starts in one method and ends in another is a `Stopwatch` kept as a plain value; its node is pushed where it stops.
- **Readers get a snapshot.** `take_snapshot()` takes the nodes out and leaves the store empty, so the store goes on collecting while the snapshot is read. It does not compile while a scope is open. When to take it is the owner's choice.
- **One writer.** Everything is written through `&mut`. Work on another thread collects into a store of its own.

---

## How

```rust
let mut store = MetricStore::create();

{
    let mut render = store.open_scope("render");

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

- `MetricStore::create()` makes an empty store.
- `open_scope(name)` on the store or on a scope gives a `MetricScope` that lies there as a container once dropped. A scope stays in the tree even when nothing was pushed into it.
- `push(node)` on a scope puts the node at the end of that scope; on the store, at the end of the top level.
- A name is anything that turns into `Cow<'static, str>`: `"culled"` or `format!("mip {index}")`. In a node it is written with `.into()`.
- `take_snapshot()` gives a `MetricSnapshot` and leaves the store empty.
- `snapshot.nodes` are the top-level nodes in the order they were put. A reader walks them with one `match` over `MetricNode`.

### Nodes

| Node | Fields |
|---|---|
| `Container` | `name`, `children: Vec<MetricNode>` |
| `Measurement` | `name`, `range: TimeRange` from [`utils`](../utils/README.md#time) |
| `Count` | `name`, `value: u32` |
| `Number` | `name`, `value: f32` |
| `Boolean` | `name`, `value: bool` |
| `Bytes` | `name`, `value: u64` |
