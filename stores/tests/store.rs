use bytes::Bytes;
use metric_store::{MetricNode, MetricStore};
use std::thread;
use stores::{ResourceId, Store, StoreError, StoreInput};

const MESH: u64 = 1;
const SKELETON: u64 = 2;

fn metrics(store: &Store) -> Vec<MetricNode> {
    let mut metric_store = MetricStore::create("store");

    {
        let mut metric_scope = metric_store.open_scope();

        store.write_metrics(&mut metric_scope);
    }

    let mut snapshot = metric_store.take_snapshot();

    match snapshot.nodes.remove(0) {
        MetricNode::Container { children, .. } => children,
        _ => panic!("A closed scope is a container"),
    }
}

fn count(metrics: &[MetricNode], wanted: &str) -> u32 {
    metrics
        .iter()
        .find_map(|node| match node {
            MetricNode::Count { name, value } if name == wanted => Some(*value),
            _ => None,
        })
        .unwrap_or_else(|| panic!("The store wrote no count '{wanted}'"))
}

#[test]
fn new_keys_take_indices_from_base_and_send_an_order_each() {
    let store = Store::create(1000, 4);
    let orders = store.subscribe();

    let mesh = store.load(MESH).unwrap();
    let skeleton = store.load(SKELETON).unwrap();

    let mesh_order = orders.try_recv().unwrap();
    let skeleton_order = orders.try_recv().unwrap();

    assert_eq!(mesh.id, ResourceId { index: 1000, generation: 0 });
    assert_eq!(skeleton.id, ResourceId { index: 1001, generation: 0 });
    assert!(matches!(mesh_order.input, StoreInput::Key { key: MESH }));
    assert_eq!(mesh_order.id(), mesh.id);
    assert!(matches!(skeleton_order.input, StoreInput::Key { key: SKELETON }));
    assert_eq!(skeleton_order.id(), skeleton.id);
    assert!(orders.try_recv().is_err());

    drop(mesh);
    drop(skeleton);
    drop(mesh_order);
    drop(skeleton_order);

    store.destroy();
}

#[test]
fn known_key_gives_the_same_resource_without_a_new_order() {
    let store = Store::create(0, 4);
    let orders = store.subscribe();

    let first = store.load(MESH).unwrap();
    let second = store.load(MESH).unwrap();

    assert_eq!(first.id, second.id);
    assert_eq!(orders.try_iter().count(), 1);

    drop(first);
    drop(second);

    store.destroy();
}

#[test]
fn resource_is_loaded_only_after_its_order_is_finished() {
    let store = Store::create(0, 1);
    let orders = store.subscribe();

    let mesh = store.load(MESH).unwrap();

    assert!(!mesh.is_loaded());

    orders.try_recv().unwrap().finish();

    assert!(mesh.is_loaded());

    drop(mesh);

    store.destroy();
}

#[test]
fn wait_returns_once_the_order_is_finished() {
    let store = Store::create(0, 1);
    let orders = store.subscribe();

    let mesh = store.load(MESH).unwrap();
    let waiter = mesh.duplicate("waiter");

    let waiting = thread::spawn(move || waiter.wait());

    orders.try_recv().unwrap().finish();

    assert_eq!(waiting.join().unwrap(), Ok(()));
    assert!(mesh.is_loaded());

    drop(mesh);

    store.destroy();
}

#[test]
fn wait_fails_once_the_order_is_let_go_unfinished() {
    let store = Store::create(0, 1);
    let orders = store.subscribe();

    let mesh = store.load(MESH).unwrap();
    let waiter = mesh.duplicate("waiter");

    let waiting = thread::spawn(move || waiter.wait());

    drop(orders.try_recv().unwrap());

    assert_eq!(waiting.join().unwrap(), Err(StoreError::LoadFailed));
    assert!(!mesh.is_loaded());

    drop(mesh);

    store.destroy();
}

#[test]
fn resource_is_unused_only_when_neither_components_nor_its_order_hold_it() {
    let store = Store::create(0, 1);
    let orders = store.subscribe();

    let mesh = store.load(MESH).unwrap();
    let id = mesh.id;
    let order = orders.try_recv().unwrap();

    assert!(store.get_unused().is_empty());

    drop(mesh);

    assert!(store.get_unused().is_empty());

    order.finish();

    assert_eq!(store.get_unused(), [id]);
    assert!(store.get_unused().is_empty());

    store.destroy();
}

#[test]
fn unused_index_stays_taken_until_released_and_returns_with_the_next_generation() {
    let store = Store::create(0, 1);
    let orders = store.subscribe();

    let mesh = store.load(MESH).unwrap();
    let id = mesh.id;

    drop(mesh);
    drop(orders.try_recv().unwrap());

    let unused = store.get_unused();

    assert!(matches!(store.load(SKELETON), Err(StoreError::OutOfIndices)));

    store.release(&unused);

    let skeleton = store.load(SKELETON).unwrap();

    assert_eq!(
        skeleton.id,
        ResourceId {
            index: id.index,
            generation: id.generation + 1,
        }
    );

    drop(skeleton);
    drop(orders.try_recv().unwrap());

    store.destroy();
}

#[test]
fn key_loaded_again_after_it_became_unused_is_ordered_again_under_another_index() {
    let store = Store::create(0, 2);
    let orders = store.subscribe();

    let first = store.load(MESH).unwrap();
    let first_id = first.id;

    drop(first);
    drop(orders.try_recv().unwrap());

    assert_eq!(store.get_unused(), [first_id]);

    let second = store.load(MESH).unwrap();
    let order = orders.try_recv().unwrap();

    assert_ne!(second.id.index, first_id.index);
    assert_eq!(order.id(), second.id);

    drop(second);
    drop(order);

    store.destroy();
}

#[test]
fn concurrent_loads_of_the_same_keys_give_one_resource_and_one_order_per_key() {
    let store = Store::create(0, 16);
    let orders = store.subscribe();

    let loaded = thread::scope(|scope| {
        let threads = (0..8)
            .map(|_| scope.spawn(|| (0..16u64).map(|key| store.load(key).unwrap()).collect::<Vec<_>>()))
            .collect::<Vec<_>>();

        threads
            .into_iter()
            .map(|thread| thread.join().unwrap())
            .collect::<Vec<_>>()
    });

    for resources in &loaded {
        for (key, resource) in resources.iter().enumerate() {
            assert_eq!(resource.id, loaded[0][key].id);
        }
    }

    let ordered = orders.try_iter().collect::<Vec<_>>();

    assert_eq!(ordered.len(), 16);

    for order in &ordered {
        let StoreInput::Key { key } = order.input else {
            panic!("A load orders by key");
        };

        assert_eq!(order.id(), loaded[0][key as usize].id);
    }

    drop(ordered);
    drop(loaded);

    store.destroy();
}

#[test]
fn inserted_bytes_take_a_new_index_each_and_send_an_order_with_them() {
    let store = Store::create(0, 2);
    let orders = store.subscribe();

    let bytes = Bytes::from(vec![1, 2, 3]);

    let first = store.insert(bytes.clone()).unwrap();
    let second = store.insert(bytes.clone()).unwrap();

    let first_order = orders.try_recv().unwrap();
    let second_order = orders.try_recv().unwrap();

    assert_ne!(first.id, second.id);
    assert_eq!(first_order.id(), first.id);
    assert_eq!(second_order.id(), second.id);
    assert!(matches!(&first_order.input, StoreInput::Bytes { bytes: ordered } if *ordered == bytes));
    assert!(matches!(&second_order.input, StoreInput::Bytes { bytes: ordered } if *ordered == bytes));
    assert!(orders.try_recv().is_err());

    drop(first);
    drop(second);
    drop(first_order);
    drop(second_order);

    store.destroy();
}

#[test]
fn a_hash_equal_to_the_index_of_an_inserted_resource_is_a_different_resource() {
    let store = Store::create(MESH as u32, 2);
    let orders = store.subscribe();

    let atlas = store.insert(Bytes::from(vec![1, 2, 3])).unwrap();
    let mesh = store.load(MESH).unwrap();

    let atlas_order = orders.try_recv().unwrap();
    let mesh_order = orders.try_recv().unwrap();

    assert_eq!(atlas.id.index as u64, MESH);
    assert_ne!(mesh.id, atlas.id);
    assert!(matches!(atlas_order.input, StoreInput::Bytes { .. }));
    assert!(matches!(mesh_order.input, StoreInput::Key { key: MESH }));

    drop(atlas);
    drop(mesh);
    drop(atlas_order);
    drop(mesh_order);

    store.destroy();
}

#[test]
fn inserted_resource_is_unused_only_when_neither_its_holder_nor_its_order_hold_it() {
    let store = Store::create(0, 1);
    let orders = store.subscribe();

    let atlas = store.insert(Bytes::from(vec![0; 4])).unwrap();
    let id = atlas.id;
    let order = orders.try_recv().unwrap();

    drop(atlas);

    assert!(store.get_unused().is_empty());

    order.finish();

    assert_eq!(store.get_unused(), [id]);
    assert!(store.get_unused().is_empty());

    store.destroy();
}

#[test]
fn a_new_store_writes_its_capacity_whatever_the_base_and_nothing_used() {
    let store = Store::create(1000, 4);

    let metrics = metrics(&store);

    assert!(matches!(
        metrics.as_slice(),
        [
            MetricNode::Count { name: capacity, value: 4 },
            MetricNode::Count { name: used, value: 0 },
        ] if capacity == "capacity" && used == "used"
    ));

    store.destroy();
}

#[test]
fn indices_taken_by_loads_and_inserts_are_written_as_used() {
    let store = Store::create(1000, 4);
    let orders = store.subscribe();

    let mesh = store.load(MESH).unwrap();
    let atlas = store.insert(Bytes::from(vec![1, 2, 3])).unwrap();

    assert_eq!(count(&metrics(&store), "used"), 2);
    assert_eq!(count(&metrics(&store), "capacity"), 4);

    drop(mesh);
    drop(atlas);
    drop(orders.try_recv().unwrap());
    drop(orders.try_recv().unwrap());

    store.destroy();
}

#[test]
fn an_unused_index_stays_used_until_it_is_released() {
    let store = Store::create(1000, 4);
    let orders = store.subscribe();

    drop(store.load(MESH).unwrap());
    drop(orders.try_recv().unwrap());

    let unused = store.get_unused();

    assert_eq!(count(&metrics(&store), "used"), 1);

    store.release(&unused);

    assert_eq!(count(&metrics(&store), "used"), 0);

    store.destroy();
}

#[test]
fn an_index_taken_again_after_release_is_used_again() {
    let store = Store::create(1000, 1);
    let orders = store.subscribe();

    drop(store.load(MESH).unwrap());
    drop(orders.try_recv().unwrap());

    let unused = store.get_unused();

    store.release(&unused);

    let skeleton = store.load(SKELETON).unwrap();

    assert_eq!(count(&metrics(&store), "used"), 1);

    drop(skeleton);
    drop(orders.try_recv().unwrap());

    store.destroy();
}

#[test]
fn orders_left_after_the_backend_is_gone_do_not_hold_destroy() {
    let store = Store::create(0, 1);
    let orders = store.subscribe();

    drop(store.load(MESH).unwrap());
    drop(orders);

    store.destroy();
}

#[test]
#[should_panic(expected = "Unwrap of a duplicated original")]
fn destroy_with_a_held_resource_panics() {
    let store = Store::create(0, 1);
    let orders = store.subscribe();

    let _mesh = store.load(MESH).unwrap();

    drop(orders);

    store.destroy();
}
