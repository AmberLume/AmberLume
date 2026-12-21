use anyhow::{Result, anyhow};
use bytes::Bytes;
use crossbeam_channel::{Sender, unbounded};
use gpu_stores::{GpuStore, ResourceBackend};
use metric_store::{MetricNode, MetricScope, MetricStore};
use resources::ResourceKey;
use resources::ResourceReader;
use std::collections::HashMap;
use std::sync::Arc;
use stores::{ResourceId, Store};
use utils::Original;

const FRAMES_IN_FLIGHT: u32 = 3;

struct MemoryReader {
    resources: HashMap<u64, &'static [u8]>,
}

impl MemoryReader {
    fn create(count: u64) -> Self {
        Self {
            resources: (0..count).map(|key| (key, &*vec![key as u8; 4].leak())).collect(),
        }
    }
}

impl ResourceReader for MemoryReader {
    fn get_resource(&self, key: ResourceKey) -> Result<&'static [u8]> {
        Ok(self.resources[&key.value])
    }
}

#[derive(Debug, PartialEq)]
enum Event {
    Written { id: ResourceId, bytes: Vec<u8> },
    Erased { id: ResourceId },
    Destroyed,
}

struct MemoryBackend {
    fails: bool,

    events: Sender<Event>,
}

impl ResourceBackend for MemoryBackend {
    fn write(&self, id: ResourceId, bytes: Bytes) -> Result<()> {
        self.events.send(Event::Written { id, bytes: bytes.to_vec() })?;

        match self.fails {
            true => Err(anyhow!("Broken resource")),
            false => Ok(()),
        }
    }

    fn erase(&self, id: ResourceId) {
        self.events.send(Event::Erased { id }).unwrap();
    }

    fn write_metrics(&self, metric_scope: &mut MetricScope<'_>) {
        metric_scope.push(MetricNode::Boolean {
            name: "fails".into(),
            value: self.fails,
        });
    }

    fn destroy(self) {
        self.events.send(Event::Destroyed).unwrap();
    }
}

#[test]
fn every_order_is_written_once_with_its_bytes() {
    let store = Original::create(Store::create(1, 64));

    let (events, received) = unbounded();
    let reader = MemoryReader::create(64);

    let gpu_store = GpuStore::create(FRAMES_IN_FLIGHT, 4, Arc::new(reader), store.duplicate("gpu store"), MemoryBackend { fails: false, events });

    let resources = (0..64).map(|key| store.load(key).unwrap()).collect::<Vec<_>>();

    let mut written = HashMap::new();

    for _ in 0..64 {
        match received.recv().unwrap() {
            Event::Written { id, bytes } => assert!(written.insert(id.index, bytes).is_none()),
            event => panic!("Unexpected event: {:?}", event),
        }
    }

    gpu_store.destroy();

    for (key, resource) in resources.iter().enumerate() {
        assert_eq!(written[&resource.id.index], vec![key as u8; 4]);
        assert!(resource.is_loaded());
    }

    assert_eq!(received.try_iter().collect::<Vec<_>>(), vec![Event::Destroyed]);

    drop(resources);

    store.unwrap().destroy();
}

#[test]
fn inserted_bytes_reach_the_backend_as_they_are_without_the_reader() {
    let store = Original::create(Store::create(1, 1));

    let (events, received) = unbounded();
    let reader = MemoryReader::create(0);

    let gpu_store = GpuStore::create(FRAMES_IN_FLIGHT, 1, Arc::new(reader), store.duplicate("gpu store"), MemoryBackend { fails: false, events });

    let atlas = store.insert(Bytes::from(vec![7, 8, 9])).unwrap();

    assert_eq!(received.recv().unwrap(), Event::Written { id: atlas.id, bytes: vec![7, 8, 9] });

    gpu_store.destroy();

    assert!(atlas.is_loaded());

    drop(atlas);

    store.unwrap().destroy();
}

#[test]
fn a_failed_write_leaves_the_resource_unloaded() {
    let store = Original::create(Store::create(1, 1));

    let (events, received) = unbounded();
    let reader = MemoryReader::create(1);

    let gpu_store = GpuStore::create(FRAMES_IN_FLIGHT, 1, Arc::new(reader), store.duplicate("gpu store"), MemoryBackend { fails: true, events });

    let resource = store.load(0).unwrap();

    assert!(matches!(received.recv().unwrap(), Event::Written { .. }));

    gpu_store.destroy();

    assert!(!resource.is_loaded());

    drop(resource);

    store.unwrap().destroy();
}

#[test]
fn unused_resources_are_erased_after_the_frames_in_flight_and_released() {
    let store = Original::create(Store::create(1, 2));
    let orders = store.subscribe();

    let (events, received) = unbounded();
    let reader = MemoryReader::create(0);

    let mut gpu_store = GpuStore::create(FRAMES_IN_FLIGHT, 0, Arc::new(reader), store.duplicate("gpu store"), MemoryBackend { fails: false, events });

    let first = store.load(0).unwrap();
    let second = store.load(1).unwrap();

    let first_id = first.id;
    let second_id = second.id;

    for order in orders.try_iter() {
        order.finish();
    }

    drop(first);

    gpu_store.update(7);

    drop(second);

    gpu_store.update(8);
    gpu_store.update(9);

    assert!(received.try_iter().next().is_none());

    gpu_store.update(10);

    assert_eq!(received.try_iter().collect::<Vec<_>>(), vec![Event::Erased { id: first_id }]);

    gpu_store.update(11);

    assert_eq!(received.try_iter().collect::<Vec<_>>(), vec![Event::Erased { id: second_id }]);

    let third = store.load(2).unwrap();
    let fourth = store.load(3).unwrap();

    assert_eq!(third.id.generation, 1);
    assert_eq!(fourth.id.generation, 1);

    drop(third);
    drop(fourth);

    gpu_store.destroy();

    store.unwrap().destroy();
}

#[test]
fn destroy_stops_the_threads_while_the_store_is_alive() {
    let store = Original::create(Store::create(1, 1));

    let (events, _received) = unbounded();
    let reader = MemoryReader::create(0);

    let gpu_store = GpuStore::create(FRAMES_IN_FLIGHT, 4, Arc::new(reader), store.duplicate("gpu store"), MemoryBackend { fails: false, events });

    gpu_store.destroy();

    store.unwrap().destroy();
}

#[test]
fn destroy_destroys_the_backend() {
    let store = Original::create(Store::create(1, 1));

    let (events, received) = unbounded();
    let reader = MemoryReader::create(0);

    let gpu_store = GpuStore::create(FRAMES_IN_FLIGHT, 1, Arc::new(reader), store.duplicate("gpu store"), MemoryBackend { fails: false, events });

    gpu_store.destroy();

    assert_eq!(received.try_iter().collect::<Vec<_>>(), vec![Event::Destroyed]);

    store.unwrap().destroy();
}

#[test]
fn orders_not_taken_before_destroy_are_let_go_with_the_store() {
    let store = Original::create(Store::create(1, 64));

    let (events, _received) = unbounded();
    let reader = MemoryReader::create(64);

    let gpu_store = GpuStore::create(FRAMES_IN_FLIGHT, 0, Arc::new(reader), store.duplicate("gpu store"), MemoryBackend { fails: false, events });

    for key in 0..64 {
        drop(store.load(key).unwrap());
    }

    gpu_store.destroy();

    store.unwrap().destroy();
}

#[test]
fn metrics_of_the_store_and_then_of_the_backend_are_written_into_the_given_scope() {
    let store = Original::create(Store::create(1, 8));

    let (events, received) = unbounded();
    let reader = MemoryReader::create(1);

    let gpu_store = GpuStore::create(FRAMES_IN_FLIGHT, 1, Arc::new(reader), store.duplicate("gpu store"), MemoryBackend { fails: false, events });

    let resource = store.load(0).unwrap();

    assert!(matches!(received.recv().unwrap(), Event::Written { .. }));

    let mut metric_store = MetricStore::create("store");

    {
        let mut metric_scope = metric_store.open_scope();

        gpu_store.write_metrics(&mut metric_scope);
    }

    let snapshot = metric_store.take_snapshot();

    let MetricNode::Container { children, .. } = &snapshot.nodes[0] else {
        panic!("A closed scope is a container");
    };

    assert!(matches!(
        children.as_slice(),
        [
            MetricNode::Count { name: capacity, value: 8 },
            MetricNode::Count { name: used, value: 1 },
            MetricNode::Boolean { name: fails, value: false },
        ] if capacity == "capacity" && used == "used" && fails == "fails"
    ));

    gpu_store.destroy();

    drop(resource);

    store.unwrap().destroy();
}
