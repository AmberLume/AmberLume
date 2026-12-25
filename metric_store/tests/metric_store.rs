use metric_store::{MetricNode, MetricScope, MetricStore};
use utils::Stopwatch;

fn name(node: &MetricNode) -> &str {
    match node {
        MetricNode::Container { name, .. }
        | MetricNode::Measurement { name, .. }
        | MetricNode::Count { name, .. }
        | MetricNode::Number { name, .. }
        | MetricNode::Boolean { name, .. }
        | MetricNode::Bytes { name, .. }
        | MetricNode::Timestamp { name, .. } => name,
    }
}

fn children(node: &MetricNode) -> &[MetricNode] {
    match node {
        MetricNode::Container { children, .. } => children,
        node => panic!("'{}' is not a container", name(node)),
    }
}

fn names(nodes: &[MetricNode]) -> Vec<&str> {
    nodes.iter().map(name).collect()
}

fn upload(scope: &mut MetricScope<'_>, bytes: Result<u64, ()>) -> Result<(), ()> {
    let mut upload = scope.open_scope("upload");
    let value = bytes?;

    upload.push(MetricNode::Bytes {
        name: "uploaded".into(),
        value,
    });

    Ok(())
}

#[test]
fn a_new_store_gives_an_empty_snapshot() {
    let mut store = MetricStore::create("render");

    let snapshot = store.take_snapshot();

    assert!(snapshot.nodes.is_empty());
}

#[test]
fn a_closed_root_scope_lies_in_the_store_as_a_container_with_the_name_of_the_store() {
    let mut store = MetricStore::create("render");

    drop(store.open_scope());

    let snapshot = store.take_snapshot();

    assert_eq!(names(&snapshot.nodes), ["render"]);
    assert!(children(&snapshot.nodes[0]).is_empty());
}

#[test]
fn a_root_scope_opened_again_leaves_a_second_container_with_the_same_name() {
    let mut store = MetricStore::create("render");

    {
        let mut render = store.open_scope();

        drop(render.open_scope("first"));
    }

    {
        let mut render = store.open_scope();

        drop(render.open_scope("second"));
    }

    let snapshot = store.take_snapshot();

    assert_eq!(names(&snapshot.nodes), ["render", "render"]);
    assert_eq!(names(children(&snapshot.nodes[0])), ["first"]);
    assert_eq!(names(children(&snapshot.nodes[1])), ["second"]);
}

#[test]
fn a_node_pushed_into_the_root_scope_lies_in_its_container() {
    let mut store = MetricStore::create("render");

    {
        let mut render = store.open_scope();

        render.push(MetricNode::Count {
            name: "entities".into(),
            value: 300,
        });
    }

    let snapshot = store.take_snapshot();

    assert_eq!(names(&snapshot.nodes), ["render"]);
    assert_eq!(names(children(&snapshot.nodes[0])), ["entities"]);
}

#[test]
fn nodes_lie_in_the_order_they_were_pushed() {
    let mut store = MetricStore::create("culling");

    {
        let mut culling = store.open_scope();

        culling.push(MetricNode::Count {
            name: "culled".into(),
            value: 1240,
        });
        culling.push(MetricNode::Count {
            name: "cascades".into(),
            value: 4,
        });
        culling.push(MetricNode::Number {
            name: "depth".into(),
            value: 37.5,
        });
    }

    let snapshot = store.take_snapshot();
    let culling = children(&snapshot.nodes[0]);

    assert_eq!(names(culling), ["culled", "cascades", "depth"]);
}

#[test]
fn a_scope_opened_from_a_scope_lies_inside_its_container() {
    let mut store = MetricStore::create("render");

    {
        let mut render = store.open_scope();
        let mut main = render.open_scope("main");
        let mut pass = main.open_scope("pass");

        pass.push(MetricNode::Bytes {
            name: "uploaded".into(),
            value: 4096,
        });
    }

    let snapshot = store.take_snapshot();
    let render = children(&snapshot.nodes[0]);
    let main = children(&render[0]);
    let pass = children(&main[0]);

    assert_eq!(names(&snapshot.nodes), ["render"]);
    assert_eq!(names(render), ["main"]);
    assert_eq!(names(main), ["pass"]);
    assert_eq!(names(pass), ["uploaded"]);
}

#[test]
fn a_node_pushed_after_a_child_scope_closed_lies_next_to_its_container() {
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

        render.push(MetricNode::Boolean {
            name: "attached".into(),
            value: true,
        });
    }

    let snapshot = store.take_snapshot();
    let render = children(&snapshot.nodes[0]);

    assert_eq!(names(render), ["culling", "attached"]);
}

#[test]
fn a_scope_left_by_an_early_return_is_closed() {
    let mut store = MetricStore::create("render");

    {
        let mut render = store.open_scope();
        let uploaded = upload(&mut render, Err(()));

        render.push(MetricNode::Boolean {
            name: "attached".into(),
            value: true,
        });

        assert!(uploaded.is_err());
    }

    let snapshot = store.take_snapshot();
    let render = children(&snapshot.nodes[0]);

    assert_eq!(names(render), ["upload", "attached"]);
    assert!(children(&render[0]).is_empty());
}

#[test]
fn a_scope_that_ran_to_its_end_keeps_what_was_pushed() {
    let mut store = MetricStore::create("render");

    {
        let mut render = store.open_scope();
        let uploaded = upload(&mut render, Ok(4096));

        assert!(uploaded.is_ok());
    }

    let snapshot = store.take_snapshot();
    let render = children(&snapshot.nodes[0]);

    assert_eq!(names(render), ["upload"]);
    assert_eq!(names(children(&render[0])), ["uploaded"]);
}

#[test]
fn two_scopes_with_one_name_leave_two_containers() {
    let mut store = MetricStore::create("bloom");

    {
        let mut bloom = store.open_scope();

        drop(bloom.open_scope("mip"));
        drop(bloom.open_scope("mip"));
    }

    let snapshot = store.take_snapshot();
    let bloom = children(&snapshot.nodes[0]);

    assert_eq!(names(bloom), ["mip", "mip"]);
}

#[test]
fn a_name_is_static_or_built() {
    let mut store = MetricStore::create(format!("view {}", 2));

    {
        let mut view = store.open_scope();

        drop(view.open_scope("bloom"));
        drop(view.open_scope(format!("mip {}", 3)));
    }

    let snapshot = store.take_snapshot();
    let view = children(&snapshot.nodes[0]);

    assert_eq!(names(&snapshot.nodes), ["view 2"]);
    assert_eq!(names(view), ["bloom", "mip 3"]);
}

#[test]
fn every_kind_of_node_keeps_its_value() {
    let mut store = MetricStore::create("main");
    let stopwatch = Stopwatch::start();
    let range = stopwatch.stop();

    {
        let mut main = store.open_scope();

        main.push(MetricNode::Measurement {
            name: "execute".into(),
            range,
        });
        main.push(MetricNode::Count {
            name: "entities".into(),
            value: 300,
        });
        main.push(MetricNode::Number {
            name: "depth".into(),
            value: 37.5,
        });
        main.push(MetricNode::Boolean {
            name: "ready".into(),
            value: true,
        });
        main.push(MetricNode::Bytes {
            name: "uploaded".into(),
            value: 4096,
        });
        main.push(MetricNode::Timestamp {
            name: "start".into(),
            value: 183_408_732_440_375,
        });
    }

    let snapshot = store.take_snapshot();
    let main = children(&snapshot.nodes[0]);

    let MetricNode::Measurement { range: kept, .. } = &main[0] else {
        panic!("'{}' is not a measurement", name(&main[0]));
    };

    assert_eq!(kept.start, range.start);
    assert_eq!(kept.end, range.end);
    assert!(matches!(&main[1], MetricNode::Count { value: 300, .. }));
    assert!(matches!(&main[2], MetricNode::Number { value, .. } if *value == 37.5));
    assert!(matches!(&main[3], MetricNode::Boolean { value: true, .. }));
    assert!(matches!(&main[4], MetricNode::Bytes { value: 4096, .. }));
    assert!(matches!(&main[5], MetricNode::Timestamp { value: 183_408_732_440_375, .. }));
}

#[test]
fn taking_a_snapshot_leaves_the_store_empty() {
    let mut store = MetricStore::create("render");

    drop(store.open_scope());
    store.take_snapshot();

    let snapshot = store.take_snapshot();

    assert!(snapshot.nodes.is_empty());
}

#[test]
fn a_snapshot_keeps_its_nodes_while_the_store_collects_the_next() {
    let mut store = MetricStore::create("render");

    {
        let mut render = store.open_scope();

        drop(render.open_scope("first"));
    }

    let snapshot = store.take_snapshot();

    {
        let mut render = store.open_scope();

        drop(render.open_scope("second"));
    }

    let next = store.take_snapshot();

    assert_eq!(names(children(&snapshot.nodes[0])), ["first"]);
    assert_eq!(names(children(&next.nodes[0])), ["second"]);
}
