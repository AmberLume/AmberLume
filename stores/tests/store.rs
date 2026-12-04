use crossbeam_channel::unbounded;
use std::thread;
use stores::{ResourceId, Store, StoreError};

const MESH: u64 = 1;
const SKELETON: u64 = 2;

#[test]
fn new_keys_take_indices_from_base_and_send_an_order_each() {
    let (sender, orders) = unbounded();
    let store = Store::create(1000, 4, sender);

    let mesh = store.load(MESH).unwrap();
    let skeleton = store.load(SKELETON).unwrap();

    let mesh_order = orders.try_recv().unwrap();
    let skeleton_order = orders.try_recv().unwrap();

    assert_eq!(mesh.id, ResourceId { index: 1000, generation: 0 });
    assert_eq!(skeleton.id, ResourceId { index: 1001, generation: 0 });
    assert_eq!(mesh_order.key, MESH);
    assert_eq!(mesh_order.id(), mesh.id);
    assert_eq!(skeleton_order.key, SKELETON);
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
    let (sender, orders) = unbounded();
    let store = Store::create(0, 4, sender);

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
    let (sender, orders) = unbounded();
    let store = Store::create(0, 1, sender);

    let mesh = store.load(MESH).unwrap();

    assert!(!mesh.is_loaded());

    orders.try_recv().unwrap().finish();

    assert!(mesh.is_loaded());

    drop(mesh);

    store.destroy();
}

#[test]
fn wait_returns_once_the_order_is_finished() {
    let (sender, orders) = unbounded();
    let store = Store::create(0, 1, sender);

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
    let (sender, orders) = unbounded();
    let store = Store::create(0, 1, sender);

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
    let (sender, orders) = unbounded();
    let store = Store::create(0, 1, sender);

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
    let (sender, orders) = unbounded();
    let store = Store::create(0, 1, sender);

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
    let (sender, orders) = unbounded();
    let store = Store::create(0, 2, sender);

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
    let (sender, orders) = unbounded();
    let store = Store::create(0, 16, sender);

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
        assert_eq!(order.id(), loaded[0][order.key as usize].id);
    }

    drop(ordered);
    drop(loaded);

    store.destroy();
}

#[test]
fn orders_left_after_the_backend_is_gone_do_not_hold_destroy() {
    let (sender, orders) = unbounded();
    let store = Store::create(0, 1, sender);

    drop(store.load(MESH).unwrap());
    drop(orders);

    store.destroy();
}

#[test]
#[should_panic(expected = "The backend takes orders until it is destroyed")]
fn load_without_a_backend_panics() {
    let (sender, orders) = unbounded();
    let store = Store::create(0, 1, sender);

    drop(orders);

    let _mesh = store.load(MESH);
}

#[test]
#[should_panic(expected = "Unwrap of a duplicated original")]
fn destroy_with_a_held_resource_panics() {
    let (sender, orders) = unbounded();
    let store = Store::create(0, 1, sender);

    let _mesh = store.load(MESH).unwrap();

    drop(orders);

    store.destroy();
}
