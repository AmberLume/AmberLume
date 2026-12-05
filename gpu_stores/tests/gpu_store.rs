use anyhow::{Result, anyhow};
use crossbeam_channel::{Sender, unbounded};
use gpu_stores::{GpuStore, ResourceBackend};
use resources::ResourceReader;
use std::collections::HashMap;
use std::sync::Arc;
use stores::{ResourceId, Store};

const FRAMES_IN_FLIGHT: u32 = 3;

struct MemoryReader {
    resources: HashMap<u64, Vec<u8>>,
}

impl MemoryReader {
    fn create(count: u64) -> Self {
        Self {
            resources: (0..count).map(|key| (key, vec![key as u8; 4])).collect(),
        }
    }
}

impl ResourceReader for MemoryReader {
    fn get_resource(&self, _name: &str) -> Result<&[u8]> {
        unreachable!()
    }

    fn get_resource_by_key(&self, key: u64) -> Result<&[u8]> {
        Ok(&self.resources[&key])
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
    fn write(&self, id: ResourceId, bytes: &[u8]) -> Result<()> {
        self.events.send(Event::Written { id, bytes: bytes.to_vec() })?;

        match self.fails {
            true => Err(anyhow!("Broken resource")),
            false => Ok(()),
        }
    }

    fn erase(&self, id: ResourceId) {
        self.events.send(Event::Erased { id }).unwrap();
    }

    fn destroy(self) {
        self.events.send(Event::Destroyed).unwrap();
    }
}

#[test]
fn every_order_is_written_once_with_its_bytes() {
    let (sender, orders) = unbounded();
    let store = Store::create(1, 64, sender);

    let (events, received) = unbounded();
    let reader = MemoryReader::create(64);

    let gpu_store = GpuStore::create(FRAMES_IN_FLIGHT, 4, Arc::new(reader), orders, MemoryBackend { fails: false, events });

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

    store.destroy();
}

#[test]
fn a_failed_write_leaves_the_resource_unloaded() {
    let (sender, orders) = unbounded();
    let store = Store::create(1, 1, sender);

    let (events, received) = unbounded();
    let reader = MemoryReader::create(1);

    let gpu_store = GpuStore::create(FRAMES_IN_FLIGHT, 1, Arc::new(reader), orders, MemoryBackend { fails: true, events });

    let resource = store.load(0).unwrap();

    assert!(matches!(received.recv().unwrap(), Event::Written { .. }));

    gpu_store.destroy();

    assert!(!resource.is_loaded());

    drop(resource);

    store.destroy();
}

#[test]
fn erased_resources_come_back_after_the_frames_in_flight() {
    let (_sender, orders) = unbounded();

    let (events, received) = unbounded();
    let reader = MemoryReader::create(0);

    let mut gpu_store = GpuStore::create(FRAMES_IN_FLIGHT, 1, Arc::new(reader), orders, MemoryBackend { fails: false, events });

    let first = ResourceId { index: 1, generation: 0 };
    let second = ResourceId { index: 2, generation: 0 };

    gpu_store.erase(7, &[first]);
    gpu_store.erase(8, &[second]);

    assert!(gpu_store.get_erased(8).is_empty());
    assert!(received.try_iter().next().is_none());

    assert_eq!(gpu_store.get_erased(9), vec![first]);
    assert_eq!(received.try_iter().collect::<Vec<_>>(), vec![Event::Erased { id: first }]);

    assert_eq!(gpu_store.get_erased(10), vec![second]);
    assert_eq!(received.try_iter().collect::<Vec<_>>(), vec![Event::Erased { id: second }]);

    gpu_store.destroy();
}

#[test]
fn destroy_stops_the_threads_while_the_store_is_alive() {
    let (sender, orders) = unbounded();
    let store = Store::create(1, 1, sender);

    let (events, _received) = unbounded();
    let reader = MemoryReader::create(0);

    let gpu_store = GpuStore::create(FRAMES_IN_FLIGHT, 4, Arc::new(reader), orders, MemoryBackend { fails: false, events });

    gpu_store.destroy();

    store.destroy();
}

#[test]
fn destroy_destroys_the_backend() {
    let (_sender, orders) = unbounded();

    let (events, received) = unbounded();
    let reader = MemoryReader::create(0);

    let gpu_store = GpuStore::create(FRAMES_IN_FLIGHT, 1, Arc::new(reader), orders, MemoryBackend { fails: false, events });

    gpu_store.destroy();

    assert_eq!(received.try_iter().collect::<Vec<_>>(), vec![Event::Destroyed]);
}

#[test]
fn orders_not_taken_before_destroy_are_let_go() {
    let (sender, orders) = unbounded();
    let store = Store::create(1, 64, sender);

    let (events, _received) = unbounded();
    let reader = MemoryReader::create(64);

    let gpu_store = GpuStore::create(FRAMES_IN_FLIGHT, 1, Arc::new(reader), orders, MemoryBackend { fails: false, events });

    for key in 0..64 {
        drop(store.load(key).unwrap());
    }

    gpu_store.destroy();

    assert_eq!(store.get_unused().len(), 64);

    store.destroy();
}
