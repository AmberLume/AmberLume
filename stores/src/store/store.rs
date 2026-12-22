use crate::resource::resource::Resource;
use crate::resource::resource_id::ResourceId;
use crate::store::indices::Indices;
use crate::store::resource_key::ResourceKey;
use crate::store::store_error::StoreError;
use crate::store::store_input::StoreInput;
use crate::store::store_order::StoreOrder;
use bytes::Bytes;
use crossbeam_channel::{Receiver, Sender, unbounded};
use metric_store::{MetricNode, MetricScope};
use parking_lot::Mutex;
use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::sync::OnceLock;
use utils::{Duplicate, Original};

pub struct Store {
    resources: Mutex<HashMap<ResourceKey, Original<Resource>>>,
    indices: Mutex<Indices>,

    orders: Sender<StoreOrder>,
    subscription: Receiver<StoreOrder>,
}

impl Store {
    pub fn create(base: u32, capacity: u32) -> Self {
        let (orders, subscription) = unbounded();

        Self {
            resources: Mutex::new(HashMap::new()),
            indices: Mutex::new(Indices::create(base, capacity)),

            orders,
            subscription,
        }
    }

    pub fn subscribe(&self) -> Receiver<StoreOrder> {
        self.subscription.clone()
    }

    pub fn load(&self, key: u64) -> Result<Duplicate<Resource>, StoreError> {
        let mut resources = self.resources.lock();

        let entry = match resources.entry(ResourceKey::Hash { hash: key }) {
            Entry::Occupied(entry) => return Ok(entry.get().duplicate("store load")),
            Entry::Vacant(entry) => entry,
        };

        let id = self.indices.lock().acquire()?;

        let resource = Original::create(Resource {
            id,
            state: OnceLock::new(),
        });

        let order = StoreOrder {
            input: StoreInput::Key { key },
            resource: resource.duplicate("store order"),
        };
        let duplicate = resource.duplicate("store load");

        entry.insert(resource);

        self.orders
            .send(order)
            .expect("The store keeps the receiving end of its orders");

        Ok(duplicate)
    }

    pub fn insert(&self, bytes: Bytes) -> Result<Duplicate<Resource>, StoreError> {
        let id = self.indices.lock().acquire()?;

        let resource = Original::create(Resource {
            id,
            state: OnceLock::new(),
        });

        let order = StoreOrder {
            input: StoreInput::Bytes { bytes },
            resource: resource.duplicate("store order"),
        };
        let duplicate = resource.duplicate("store insert");

        self.resources
            .lock()
            .insert(ResourceKey::Index { index: id.index }, resource);

        self.orders
            .send(order)
            .expect("The store keeps the receiving end of its orders");

        Ok(duplicate)
    }

    pub fn get_unused(&self) -> Vec<ResourceId> {
        self.resources
            .lock()
            .extract_if(|_, resource| resource.duplicate_count() == 0)
            .map(|(_, resource)| resource.unwrap().id)
            .collect()
    }

    pub fn release(&self, released: &[ResourceId]) {
        let mut indices = self.indices.lock();

        for id in released {
            indices.release(*id);
        }
    }

    pub fn write_metrics(&self, metric_scope: &mut MetricScope<'_>) {
        let indices = self.indices.lock();

        metric_scope.push(MetricNode::Count {
            name: "capacity".into(),
            value: indices.capacity(),
        });
        metric_scope.push(MetricNode::Count {
            name: "used".into(),
            value: indices.used(),
        });
    }

    pub fn destroy(self) {
        self.subscription.try_iter().for_each(drop);

        for (_, resource) in self.resources.into_inner() {
            resource.unwrap();
        }
    }
}
