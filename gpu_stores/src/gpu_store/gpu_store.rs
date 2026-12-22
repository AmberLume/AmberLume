use crate::backend::resource_backend::ResourceBackend;
use bytes::Bytes;
use crossbeam_channel::{Sender, select, unbounded};
use logger::error;
use metric_store::MetricScope;
use resources::ResourceKey;
use resources::ResourceReader;
use std::sync::Arc;
use std::thread::{Builder, JoinHandle};
use stores::{ResourceId, Store, StoreInput};
use utils::{Duplicate, Original};

pub struct GpuStore<B: ResourceBackend> {
    store: Duplicate<Store>,
    backend: Original<B>,

    erasures: Vec<Vec<ResourceId>>,

    threads: Vec<JoinHandle<()>>,

    stop: Sender<()>,
}

impl<B: ResourceBackend> GpuStore<B> {
    pub fn create(
        frames_in_flight: u32,
        threads: usize,
        reader: Arc<dyn ResourceReader>,
        store: Duplicate<Store>,
        backend: B,
    ) -> Self {
        let backend = Original::create(backend);

        let (stop, stopped) = unbounded::<()>();

        let threads = (0..threads)
            .map(|_| {
                let backend = backend.duplicate("gpu store thread");
                let reader = reader.clone();
                let orders = store.subscribe();
                let stopped = stopped.clone();

                Builder::new()
                    .name("gpu store".into())
                    .spawn(move || {
                        loop {
                            select! {
                                recv(orders) -> order => match order {
                                    Ok(order) => {
                                        let bytes = match &order.input {
                                            StoreInput::Key { key } => reader
                                                .get_resource(ResourceKey::new(*key))
                                                .map(Bytes::from_static),
                                            StoreInput::Bytes { bytes } => Ok(bytes.clone()),
                                        };

                                        let written = bytes.and_then(|bytes| backend.write(order.id(), bytes));

                                        match written {
                                            Ok(()) => order.finish(),
                                            Err(error) => match &order.input {
                                                StoreInput::Key { key } => error!("Failed to load resource {:016x}: {:#}", key, error),
                                                StoreInput::Bytes { .. } => error!("Failed to load resource {}: {:#}", order.id().index, error),
                                            },
                                        }
                                    }
                                    Err(_) => break,
                                },
                                recv(stopped) -> _ => break,
                            }
                        }
                    })
                    .expect("Failed to spawn a gpu store thread")
            })
            .collect();

        Self {
            store,
            backend,

            erasures: vec![Vec::new(); frames_in_flight as usize],

            threads,

            stop,
        }
    }

    pub fn update(&mut self, frame_number: u64) {
        let slot = (frame_number % self.erasures.len() as u64) as usize;

        for id in &self.erasures[slot] {
            self.backend.erase(*id);
        }

        self.store.release(&self.erasures[slot]);

        self.erasures[slot] = self.store.get_unused();
    }

    pub fn write_metrics(&self, metric_scope: &mut MetricScope<'_>) {
        self.store.write_metrics(metric_scope);
        self.backend.write_metrics(metric_scope);
    }

    pub fn destroy(self) {
        drop(self.stop);

        for thread in self.threads {
            thread.join().expect("A gpu store thread panicked");
        }

        self.backend.unwrap().destroy();
    }
}
